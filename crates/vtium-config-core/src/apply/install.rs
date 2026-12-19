//! `apply DIR` itself: the draft read and checked, file by file, then
//! tried on a running vtium, written in its order once a person keeps
//! the trial, and the step on the VTs after it: each other running vtium
//! reloads, and vtium starts and restarts where the person chose. Once k
//! keeps the trial, `apply` reads vtium.conf and the batch file again
//! before it writes them, and a file changed in another editor during the
//! trial ends the install with nothing written.
//!
//! References:
//! - ADR-1201 D5: `apply` as the privileged step that checks a draft and installs it.
//! - ADR-1401 D12, its note of 2026-12-03: the trial before `/etc/vtium` changes, the files the draft adds put in place first and taken back on a revert.
//! - ADR-1403 D8, its note of 2026-11-28 on Save's last screen: the step `apply` takes on the VTs as root.
//! - ADR-1406 D9: root asks each running vtium to reload once the files are written.
//! - ADR-1201 D5, step 2: a file changed since the draft was made is never lost.

use std::io::{self, Write};
use std::os::fd::OwnedFd;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use rustix::fs::{Mode, OFlags};

use crate::draft::Accepts;
use crate::frit::{FRIT_BYTES_MAX, Frit};
use crate::places::CONF_MAX;
use crate::schemes::install as schemes;
use crate::specimen::Helper;

use super::check::{BundleSchemes, activated, check_batch, console_check, scheme_stem};
use super::held::FritsDir;
use super::manifest::{
    BATCH, Entry, MANIFEST, MANIFEST_MAX, SYSTEM_FONT, entries, system_font_name, target,
};
use super::owners::{owned, owners, read_at};
use super::system_font::{described, install_system_font};
use super::trial::{Console, Ran, Trial};
use super::words;
use super::{CONF_MODE, Staged, Targets, hash};

/// The installed file at `path` as it is now: its hash, or `None` when
/// there is none.
fn installed(path: &Path) -> Result<Option<String>, String> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(Some(hash(&bytes))),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

/// The first of `read`'s files whose installed bytes are no longer those
/// step 2 found there, each with the hash it found, `None` for no file.
fn changed_since(read: &[(PathBuf, Option<String>)]) -> Result<Option<PathBuf>, String> {
    for (path, was) in read {
        if installed(path)? != *was {
            return Ok(Some(path.clone()));
        }
    }
    Ok(None)
}

/// Holds the configuration directory of `targets` for this `apply`
/// alone, with an exclusive lock on the folder itself that ends when the
/// descriptor returned is dropped, or when `apply` ends however it ends.
/// `Err` where another `apply` holds it. `None` where there is no
/// configuration directory, so no file in it can be written over, and a
/// folder whose file system takes no lock is used without one.
///
/// A lock still held is tried again after each `pause`, until the pauses
/// add up to [`ALONE_WAIT`], before `Err`: a child that a process forks
/// holds a copy of the process's descriptors, the lock's among them,
/// until the child runs its program, so a lock just released can stay
/// held for that moment. `apply` pauses with [`lock_pause`]; `pause`
/// returns how long it paused.
pub(super) fn alone(
    targets: &Targets,
    mut pause: impl FnMut() -> std::time::Duration,
) -> Result<Option<OwnedFd>, String> {
    use rustix::fs::{FlockOperation, flock};
    let Ok(dir) = rustix::fs::open(
        &targets.configdir,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
        Mode::empty(),
    ) else {
        return Ok(None);
    };
    let mut waited = std::time::Duration::ZERO;
    loop {
        match flock(&dir, FlockOperation::NonBlockingLockExclusive) {
            Ok(()) => return Ok(Some(dir)),
            Err(rustix::io::Errno::WOULDBLOCK) if waited < ALONE_WAIT => {
                waited += pause();
            }
            Err(rustix::io::Errno::WOULDBLOCK) => return Err(words::ANOTHER_APPLY.to_owned()),
            Err(_) => return Ok(None),
        }
    }
}

/// One pause of [`alone`]'s wait for a held lock, and how long it was.
#[expect(
    clippy::disallowed_methods,
    reason = "the install lock's wait is bounded in time: a forked child holds its copy of the lock only until it runs its program"
)]
fn lock_pause() -> std::time::Duration {
    let step = std::time::Duration::from_millis(10);
    std::thread::sleep(step);
    step
}

/// How long [`alone`] tries a held lock again before it refuses: far
/// longer than a forked child holds a copy of it, and short enough that
/// a second install is refused at once to a person.
pub(super) const ALONE_WAIT: std::time::Duration = std::time::Duration::from_millis(200);

/// Whether the batch file `target` that this install writes for
/// `targets` starts from the list of a fresh install: it is the system's,
/// and vtium reads no batch file there now, because none is installed or
/// vtium refuses the one that is. Such a file holds every file the package
/// ships, so the install keeps the record of them ([`keep_record`]).
///
/// References:
/// - ADR-1205 D4, "An upgrade activates what the package newly ships": an install that writes batch.conf from the list of a fresh install writes the record too.
fn batch_from_fresh(target: Option<&Path>, targets: &Targets) -> bool {
    use crate::batch::Installed;
    let euid = rustix::process::geteuid().as_raw();
    target.is_some_and(|path| {
        targets.is_system() && !matches!(Installed::read(path, euid), Installed::Read(_))
    })
}

/// Writes the record `record` of the files the package at `places`
/// ships, so the next upgrade adds to batch.conf only what is new after
/// this install. A record that cannot be written is said on `out` and
/// fails nothing, since the files the install wrote are in place.
fn keep_record(record: &Path, places: &vtium_settings::batch::Places, out: &mut dyn Write) {
    use vtium_settings::batch::{shipped, write_record};
    match write_record(record, &shipped(places)) {
        Ok(()) => {
            let _ = writeln!(out, "wrote\t{}", record.display());
        }
        Err(e) => {
            let _ = writeln!(out, "{}", words::record_not_written(record.display(), e));
        }
    }
}

/// What names `name` with the key `key` and so keeps it from being
/// removed, in vtium.conf's text `conf`: the top level's `key`, or a
/// look's `key` in its `[look NAME]` section (ADR-1403 D5), named with its
/// line; `None` when nothing does. A frit is named by `font-name` and a
/// color scheme by `palette`. The sections are read as the console reads
/// them, what survives their errors included.
pub fn naming(key: &str, name: &str, conf: Option<&str>) -> Option<String> {
    let conf = conf?;
    if vtium_settings::setting(conf, key).as_deref() == Some(name) {
        return Some(words::named_at_top(key));
    }
    let config = vtium_settings::sections(conf.as_bytes())?.parsed.config;
    config.looks.iter().find_map(|look| {
        look.settings
            .iter()
            .find(|s| s.key.name == key && s.value == name)
            .map(|s| words::named_in_look(key, &look.name, s.line))
    })
}

/// Whether the manifest's entry `e` writes a system font.
fn is_system_font(e: &Entry) -> bool {
    matches!(e, Entry::Write { name, .. } if system_font_name(name).is_some())
}

/// Whether the draft whose manifest reads `entries` installs system fonts
/// and nothing else: its other lines only accept problems, name the VT it
/// was saved from, or say it was saved away from the console. Such a
/// draft writes the fonts alone, with no check of vtium.conf and no
/// trial.
pub(super) fn fonts_only(entries: &[Entry]) -> bool {
    entries.iter().all(|e| {
        is_system_font(e) || matches!(e, Entry::Accept(_) | Entry::TrialVt(_) | Entry::Away)
    })
}

/// Checks the draft in `dir` and installs it: `Ok(true)` when every file
/// was written, `Ok(false)` when a write failed after the checks, and the
/// reason when the draft was refused before anything was written. The
/// private folder for the check's copies of the draft's frits goes under
/// `runtime` ([`runtime_dir`]).
pub(super) fn apply(
    dir: &Path,
    targets: &Targets,
    helper: &Helper,
    runtime: &Result<PathBuf, String>,
    out: &mut dyn Write,
) -> Result<bool, String> {
    // a trailing slash makes the kernel follow a link whatever O_NOFOLLOW
    // says, so the draft's own name is opened, without one
    let named = dir.as_os_str().as_encoded_bytes();
    let end = named
        .iter()
        .rposition(|&b| b != b'/')
        .map_or(1.min(named.len()), |i| i.saturating_add(1));
    let dir = Path::new(std::ffi::OsStr::from_bytes(
        named.get(..end).unwrap_or(named),
    ));
    let draft = rustix::fs::open(
        dir,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .map_err(|e| format!("{}: {e}", dir.display()))?;
    let owners = owners()?;
    owned(&draft, &dir.display().to_string(), &owners)?;
    let manifest = read_at(&draft, MANIFEST, MANIFEST_MAX, &owners)?;
    let manifest = String::from_utf8(manifest).map_err(|_| words::manifest_not_utf8(MANIFEST))?;
    let entries = entries(&manifest)?;
    // a live trial installs nothing under /etc, so a preview whose draft
    // installs a font set, a color scheme or a font waits for Save
    let session = entries.iter().find_map(|e| match e {
        Entry::Preview(session) => Some(session.clone()),
        _ => None,
    });
    let preview = session.is_some();
    if preview
        && entries.iter().any(
            |e| matches!(e, Entry::Write { name, .. } if name != "vtium.conf" && name != BATCH),
        )
    {
        return Err(words::PREVIEW_NEEDS_SAVE.to_owned());
    }
    // from step 2's look at the installed files to the end of step 6, no
    // other apply runs: its install would be written over once a trial is
    // kept, and its trial would stage over this one's candidate
    let _alone = alone(targets, lock_pause)?;
    let mut frits = Vec::new();
    let mut batch = None;
    let mut conf = None;
    // what step 2 found installed at the batch file's and vtium.conf's
    // places, which a trial kept with k checks again before it writes
    let mut was_read: Vec<(PathBuf, Option<String>)> = Vec::new();
    let mut removals = Vec::new();
    let mut scheme_writes: Vec<(PathBuf, Vec<u8>)> = Vec::new();
    let mut scheme_removals: Vec<PathBuf> = Vec::new();
    let mut system_fonts: Vec<Staged> = Vec::new();
    // the widest acceptance the manifest records: every problem covers a
    // missing route too
    let accepts = if entries.contains(&Entry::Accept(Accepts::Problems)) {
        Accepts::Problems
    } else if entries.contains(&Entry::Accept(Accepts::NoRoute)) {
        Accepts::NoRoute
    } else {
        Accepts::Nothing
    };
    // the system fonts the draft writes go in before the batch file, so
    // its check counts them as there, and their trust is checked once
    // each is written
    let fonts_only = fonts_only(&entries);
    let new_fonts: Vec<PathBuf> = entries
        .iter()
        .filter_map(|e| match e {
            Entry::Write { name, .. } if is_system_font(e) => target(targets, name).ok(),
            _ => None,
        })
        .collect();
    // the frits' directory passes the console's own walk before apply
    // reads anything in it, step 2's look at an installed frit included,
    // and whether or not the bundle holds vtium.conf
    let frits_dir = if entries.iter().any(|e| match e {
        Entry::Write { name, .. } | Entry::Remove { name, .. } => name.starts_with("fonts/"),
        Entry::Accept(_)
        | Entry::After(_)
        | Entry::TrialVt(_)
        | Entry::Away
        | Entry::Preview(_) => false,
    }) {
        Some(FritsDir::open(
            targets.frits.as_ref().map_err(Clone::clone)?,
        )?)
    } else {
        None
    };
    // the palette folder passes the same walk, and the schemes the bundle
    // writes are known before the batch file that may activate them is
    // checked
    let is_scheme = |e: &Entry| match e {
        Entry::Write { name, .. } | Entry::Remove { name, .. } => {
            schemes::draft_name(name).is_some()
        }
        Entry::Accept(_)
        | Entry::After(_)
        | Entry::TrialVt(_)
        | Entry::Away
        | Entry::Preview(_) => false,
    };
    let mut schemes_dir = if entries.iter().any(is_scheme) {
        Some(schemes::Folder::open(&crate::schemes::folder(targets)?)?)
    } else {
        None
    };
    let new_schemes: Vec<PathBuf> = entries
        .iter()
        .filter_map(|e| match e {
            Entry::Write { name, .. } if is_scheme(e) => target(targets, name).ok(),
            _ => None,
        })
        .collect();
    for entry in &entries {
        let (name, was) = match entry {
            Entry::Write { name, was } => (name, was.clone()),
            Entry::Remove { name, was } => (name, Some(was.clone())),
            Entry::Accept(_)
            | Entry::After(_)
            | Entry::TrialVt(_)
            | Entry::Away
            | Entry::Preview(_) => {
                continue;
            }
        };
        let path = target(targets, name)?;
        // step 2: a file changed since the draft was made is never lost
        let scheme = schemes::draft_name(name).is_some();
        let now = match (&frits_dir, &schemes_dir) {
            (_, Some(held)) if scheme => held.installed(&path)?,
            (Some(held), _) if name.starts_with("fonts/") => held.installed(&path)?,
            _ => installed(&path)?,
        };
        if now != was {
            return Err(words::would_undo(path.display()));
        }
        let Entry::Write { .. } = entry else {
            if scheme {
                scheme_removals.push(path);
            } else {
                removals.push(path);
            }
            continue;
        };
        if scheme {
            let bytes = schemes::read(&draft, name, |folder, file, max| {
                owned(folder, schemes::DRAFT_FOLDER, &owners)?;
                read_at(folder, file, max, &owners)
            })?;
            scheme_writes.push((path, bytes));
            continue;
        }
        if let Some(font) = system_font_name(name) {
            let folder = rustix::fs::openat(
                &draft,
                SYSTEM_FONT,
                OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
                Mode::empty(),
            )
            .map_err(|e| format!("{SYSTEM_FONT}: {e}"))?;
            owned(&folder, SYSTEM_FONT, &owners)?;
            let bytes = read_at(&folder, font, crate::outline::OUTLINE_BYTES_MAX, &owners)
                .map_err(|e| format!("{SYSTEM_FONT}/{e}"))?;
            described(helper, name, font, &bytes)?;
            system_fonts.push(Staged {
                target: path,
                bytes: Some(bytes),
                frit: false,
            });
            continue;
        }
        let bytes = match name.strip_prefix("fonts/") {
            Some(file) => {
                // a set of the catalog's name is never installed beside it,
                // and the name is looked up through the checked directory,
                // never by its path, which a link in a category folder
                // could lead elsewhere
                if let (Some(held), Some(stem)) = (&frits_dir, file.strip_suffix(".vtfrit")) {
                    crate::switch::unheld_at(&held.dir, &held.path, stem)?;
                }
                let fonts = rustix::fs::openat(
                    &draft,
                    "fonts",
                    OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
                    Mode::empty(),
                )
                .map_err(|e| format!("fonts: {e}"))?; // not on screen: a folder's name and the error, which no words surround
                owned(&fonts, "fonts", &owners)?;
                let bytes = read_at(
                    &fonts,
                    file,
                    u64::try_from(FRIT_BYTES_MAX).unwrap_or(0),
                    &owners,
                )
                .map_err(|e| format!("fonts/{e}"))?;
                let stem = file.strip_suffix(".vtfrit").unwrap_or(file);
                Frit::parse(&bytes, &path, stem).map_err(|e| match e.line {
                    0 => words::not_a_font_set(name),
                    n => words::bad_font_set_line(name, n),
                })?;
                bytes
            }
            None if name == BATCH => {
                let bytes = read_at(
                    &draft,
                    name,
                    u64::try_from(vtium_settings::batch::BATCH_MAX).unwrap_or(0),
                    &owners,
                )?;
                let new: Vec<PathBuf> = new_schemes.iter().chain(&new_fonts).cloned().collect();
                check_batch(&bytes, &path, &new)?;
                bytes
            }
            None => read_at(&draft, name, CONF_MAX, &owners)?,
        };
        let staged = Staged {
            target: path,
            bytes: Some(bytes),
            frit: name.starts_with("fonts/"),
        };
        match name.as_str() {
            "vtium.conf" => {
                was_read.push((staged.target.clone(), was));
                conf = Some(staged);
            }
            BATCH => {
                was_read.push((staged.target.clone(), was));
                batch = Some(staged);
            }
            _ => frits.push(staged),
        }
    }
    if fonts_only && !system_fonts.is_empty() {
        let mut failed = false;
        for font in &system_fonts {
            install_system_font(font, &mut failed, out);
        }
        return Ok(!failed);
    }
    // a draft that moves the frits' directory writes or removes no frit,
    // whose path was taken from the directory before the move
    if let Some(c) = &conf
        && !(frits.is_empty() && removals.is_empty())
    {
        let key = vtium_settings::keys::FONT_FRITS.name;
        let after = vtium_settings::setting(
            &String::from_utf8_lossy(c.bytes.as_deref().unwrap_or_default()),
            key,
        );
        let before = std::fs::read(targets.configdir.join("vtium.conf"))
            .ok()
            .and_then(|bytes| vtium_settings::setting(&String::from_utf8_lossy(&bytes), key));
        if after != before {
            return Err(words::FRITS_MOVE_FIRST.to_owned());
        }
    }
    // a frit vtium.conf names after the save is never removed. This
    // refusal comes before the console's check, which would refuse the
    // same removal as a font-name that names no font, in fewer words
    let conf_text = match &conf {
        Some(c) => String::from_utf8_lossy(c.bytes.as_deref().unwrap_or_default()).into_owned(),
        None => std::fs::read_to_string(targets.configdir.join("vtium.conf")).unwrap_or_default(),
    };
    for path in &removals {
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        if let Some(by) = naming(vtium_settings::keys::FONT_NAME.name, stem, Some(&conf_text)) {
            return Err(words::not_removed(path.display(), &by));
        }
    }
    for path in &scheme_removals {
        let stem = scheme_stem(path);
        if let Some(by) = crate::schemes::naming(&stem, &conf_text) {
            return Err(crate::schemes::words::named(&stem, &by));
        }
    }
    // step 3: the console's own check, on copies root made, so what is
    // checked is what is written. A bundle that changes font sets or color
    // schemes but holds no vtium.conf is checked too, with the installed
    // vtium.conf, since a font set or a scheme it adds, replaces or removes
    // can change the verdict
    let schemes = BundleSchemes {
        writes: &scheme_writes,
        removals: &scheme_removals,
    };
    if conf.is_some() || !(frits.is_empty() && removals.is_empty() && schemes.is_empty()) {
        let active = batch
            .as_ref()
            .map(|b| activated(b.bytes.as_deref().unwrap_or_default(), &b.target))
            .unwrap_or_default();
        console_check(
            dir,
            targets,
            runtime,
            (&frits, &removals),
            schemes,
            &active,
            conf.as_ref(),
            accepts,
            out,
        )?;
    }
    // what the person chose for the VTs, and whether this install writes
    // anything a running vtium reads again when it reloads
    let after = entries.iter().find_map(|e| match e {
        Entry::After(after) => Some(*after),
        _ => None,
    });
    let reloads = conf.is_some()
        || batch.is_some()
        || !frits.is_empty()
        || !removals.is_empty()
        || !scheme_writes.is_empty()
        || !scheme_removals.is_empty();
    // away from the console, as over ssh, no key of the
    // person's reaches vtium's banner: the install runs no trial, and the
    // running sessions keep what they run until the next login
    let away = !preview && entries.iter().any(|e| matches!(e, Entry::Away));
    if away && reloads {
        super::trial::away(out);
    }
    // the trial: an install that writes vtium.conf or the batch file is
    // tried on a running vtium before anything under /etc/vtium changes.
    // A preview is such a trial, which only the session that asked can
    // keep, and needs a vtium to show it
    let mut trial = if away {
        None
    } else if conf.is_some() || batch.is_some() {
        stage_trial(
            &entries,
            targets,
            conf.as_ref(),
            batch.as_ref(),
            preview,
            out,
        )?
    } else if preview {
        return Err(words::PREVIEW_NOTHING.to_owned());
    } else {
        None
    };
    if preview && trial.is_none() {
        return Err(words::PREVIEW_NO_CONSOLE.to_owned());
    }
    // a preview writes nothing: where k kept it, vtium runs the candidate
    // for the session that asked until that session ends
    if let (Some(session), Some(mut running)) = (session, trial.take_if(|_| preview)) {
        let kept = running.preview(session, out).map(|()| true);
        running.end();
        return kept;
    }
    // the files the draft adds, which nothing running names, go in before
    // the trial, since the candidate may name them; the others wait for k
    let added: Vec<PathBuf> = if trial.is_some() {
        entries
            .iter()
            .filter_map(|e| match e {
                Entry::Write { name, was: None } if name != "vtium.conf" && name != BATCH => {
                    target(targets, name).ok()
                }
                _ => None,
            })
            .collect()
    } else {
        Vec::new()
    };
    let early = |path: &Path| added.iter().any(|a| a == path);
    let (early_fonts, late_fonts): (Vec<Staged>, Vec<Staged>) =
        system_fonts.into_iter().partition(|f| early(&f.target));
    let (early_schemes, late_schemes): (Vec<_>, Vec<_>) =
        scheme_writes.into_iter().partition(|(path, _)| early(path));
    let (early_frits, late_frits): (Vec<Staged>, Vec<Staged>) =
        frits.into_iter().partition(|f| early(&f.target));
    let batch_target = batch.as_ref().map(|b| b.target.clone());
    let record = batch_from_fresh(batch_target.as_deref(), targets);
    let mut failed = false;
    for font in &early_fonts {
        install_system_font(font, &mut failed, out);
    }
    if let Some(held) = &mut schemes_dir {
        held.write_each(&early_schemes, &mut failed, out);
    }
    for frit in &early_frits {
        write_one(frit, frits_dir.as_ref(), &mut failed, out);
    }
    // the files the draft added go when the trial ends without k, and when
    // one of them could not be written, since then nothing is tried
    let added = Added {
        fonts: &early_fonts,
        schemes: &early_schemes,
        frits: &early_frits,
    };
    if let Some(mut running) = trial.take() {
        if failed {
            running.end();
            added.take_back(schemes_dir.as_ref(), frits_dir.as_ref(), out);
        } else {
            match running.run(out) {
                // a file changed in another editor while the trial ran is
                // never written over: vtium goes back, and the install
                // ends as a refused one does
                Ran::Kept => match changed_since(&was_read)? {
                    Some(path) => {
                        let why = running.changed(&path, out);
                        running.end();
                        added.take_back(schemes_dir.as_ref(), frits_dir.as_ref(), out);
                        return Err(why);
                    }
                    None => trial = Some(running),
                },
                Ran::Untried => running.end(),
                Ran::Ended(why) => {
                    running.end();
                    added.take_back(schemes_dir.as_ref(), frits_dir.as_ref(), out);
                    return Err(why);
                }
            }
        }
    }
    // the rest of step 4, once k kept the trial or where none ran: system
    // fonts, color schemes, frits, the batch file, vtium.conf, then the
    // frits' removals and the schemes' removals
    let candidate: Vec<Staged> = late_frits.into_iter().chain(batch).chain(conf).collect();
    let removals: Vec<Staged> = removals
        .into_iter()
        .map(|target| Staged {
            target,
            bytes: None,
            frit: true,
        })
        .collect();
    for font in &late_fonts {
        install_system_font(font, &mut failed, out);
    }
    if let Some(held) = &mut schemes_dir {
        held.write_each(&late_schemes, &mut failed, out);
    }
    for staged in &candidate {
        write_one(staged, frits_dir.as_ref(), &mut failed, out);
    }
    // from here /etc/vtium holds the configuration the trial kept, the
    // batch file and vtium.conf included, whatever the removals do
    let in_place = !failed;
    for staged in &removals {
        write_one(staged, frits_dir.as_ref(), &mut failed, out);
    }
    if let Some(held) = &schemes_dir {
        held.remove_each(&scheme_removals, &mut failed, out);
    }
    if record && !failed {
        keep_record(
            &crate::places::system_shipped_record(),
            &crate::places::system_batch_places(),
            out,
        );
    }
    // a kept trial ends once /etc/vtium holds the candidate, and its vtium
    // reloads what was written after k; or it goes back when the
    // candidate could not all be written. A removal that fails after the
    // candidate is written leaves the trial kept, since vtium then runs
    // what /etc/vtium holds
    let tried = trial.as_mut().map(|kept| {
        let reload = if in_place {
            if failed {
                let _ = writeln!(out, "{}", words::trial_kept_not_all_removed(kept.vt));
            }
            kept.installed(out)
        } else {
            kept.revert(out);
            None
        };
        (kept.vt, reload)
    });
    // away from the console nothing tried the files, so no running vtium
    // reloads them: each that would have run the trial hears that they
    // wait for its next session, which nothing restarts, and the next
    // login on each VT takes the change
    let waited = (away && reloads && !failed)
        .then(|| super::trial::run_dir(targets))
        .flatten()
        .map(|run| crate::vts::wait_all(&run))
        .unwrap_or_default();
    // step 6: only the system's files are read by vtium on the VTs. Each
    // other running vtium reloads them, whatever the person answered,
    // since a reload ends no session, as the trial's did as it ended; the
    // answer decides only the start and the restart, and with no answer
    // recorded the caller takes that step
    if !failed && reloads && targets.is_system() {
        let conf =
            std::fs::read_to_string(targets.configdir.join("vtium.conf")).unwrap_or_default();
        let mut reloaded = match away {
            true => waited,
            false => crate::places::run_dir()
                .map(|run| crate::vts::reload_all(&run, tried.as_ref().map(|(vt, _)| *vt)))
                .unwrap_or_default(),
        };
        if let Some((vt, Some(reload))) = tried {
            reloaded.insert(vt, reload);
        }
        // the person runs the commands it prints for later as a user,
        // through the tool that ran apply
        let shown: Vec<std::ffi::OsString> = super::invoking_tool(|k| std::env::var(k).ok())
            .into_iter()
            .map(Into::into)
            .collect();
        crate::vts::after_apply(
            after.unwrap_or_default(),
            &conf,
            &targets.vtium,
            &shown,
            crate::vts::Outcome {
                reloaded,
                trial: away.then_some(crate::vts::Trial::Away),
                ..Default::default()
            },
            &mut crate::vts::run_as_root,
            out,
        );
    }
    // a kept trial holds the signals that end apply until here, so none
    // ends it while it writes or takes the step on the VTs
    drop(trial);
    Ok(!failed)
}

/// Writes or removes one file of step 4, `staged`, a frit through the
/// held frits' directory `frits_dir`, and prints `wrote PATH`, `removed
/// PATH` or `failed PATH` with the reason; once `failed` is set, it
/// writes nothing and prints `not written PATH`.
fn write_one(
    staged: &Staged,
    frits_dir: Option<&FritsDir>,
    failed: &mut bool,
    out: &mut dyn Write,
) {
    let path = staged.target.display();
    if *failed {
        let _ = writeln!(out, "{}", words::not_written(&path));
        return;
    }
    let result = match (&staged.bytes, staged.frit.then_some(frits_dir)) {
        (Some(bytes), None) => {
            vtium_settings::install_file(&staged.target, bytes, CONF_MODE).map(|()| "wrote")
        }
        (Some(bytes), Some(Some(held))) => held.install(&staged.target, bytes).map(|()| "wrote"),
        (None, Some(Some(held))) => held.remove(&staged.target).map(|()| "removed"),
        // apply holds the frits' directory whenever it writes or removes
        // a frit, so neither of these happens
        (None, None) | (_, Some(None)) => {
            Err(io::Error::other("the frits' directory is not open")) // not on screen: apply never reaches this case, as the comment above says
        }
    };
    match result {
        Ok(done) => {
            let _ = writeln!(out, "{done}\t{path}");
        }
        Err(e) => {
            let _ = writeln!(out, "failed\t{path}\t{e}");
            *failed = true;
        }
    }
}

/// The trial of an install that writes vtium.conf, `conf`, or the batch
/// file, `batch`, for `targets`: the candidate staged for the vtium the
/// trial runs on, of those under the run directory, the VT the manifest's
/// `entries` name first. The run directory is [`super::trial::run_dir`]'s:
/// for the system, the one [`crate::places::run_dir`] names, which a test
/// build never takes from the host; other targets have theirs in their
/// configuration directory, and a test may name a short one, as the fake
/// console's test does. Each of the two files the draft does not
/// write is staged as installed, so the candidate is whole, but only where
/// vtium reads the installed file ([`read_conf`], [`read_batch`]): one it
/// refuses is left out, as vtium leaves it out, and `apply` says so on
/// `out`. `None`, said
/// on `out` for the system's directories and for a `preview`, where no
/// vtium with a control socket runs. `Err` says why nothing was staged.
fn stage_trial(
    entries: &[Entry],
    targets: &Targets,
    conf: Option<&Staged>,
    batch: Option<&Staged>,
    preview: bool,
    out: &mut dyn Write,
) -> Result<Option<Trial>, String> {
    let run = super::trial::run_dir(targets);
    let own = entries.iter().find_map(|e| match e {
        Entry::TrialVt(vt) => Some(*vt),
        _ => None,
    });
    let found = run
        .as_deref()
        .and_then(|run| Some((run, Console::find(run, own)?)));
    let Some((run, console)) = found else {
        if preview {
            super::trial::no_preview(out);
        } else if targets.is_system() {
            super::trial::none(out);
        }
        return Ok(None);
    };
    let euid = rustix::process::geteuid().as_raw();
    let conf = match conf {
        Some(staged) => staged.bytes.clone(),
        None => read_conf(&targets.configdir.join("vtium.conf"), euid, out),
    };
    let batch = match batch {
        Some(staged) => staged.bytes.clone(),
        None => read_batch(&crate::batch::batch_file(targets), euid, out),
    };
    let files: Vec<(&str, &[u8])> = [
        (super::trial::CONF, conf.as_deref()),
        (super::trial::BATCH, batch.as_deref()),
    ]
    .into_iter()
    .filter_map(|(name, bytes)| Some((name, bytes?)))
    .collect();
    Trial::stage(console, run, &files).map(Some)
}

/// The installed vtium.conf at `path` as vtium reads it when it runs as
/// `euid`, for the trial's candidate: its bytes where vtium reads it,
/// `None` where none is installed or vtium refuses it, which `apply` then
/// says on `out`. A copy that `apply` stages is root's, so the candidate
/// never carries a file that vtium would not read itself.
///
/// References:
/// - ADR-1403 D3: vtium reads vtium.conf only where nobody but root, or the user it runs as, could have written it.
fn read_conf(path: &Path, euid: u32, out: &mut dyn Write) -> Option<Vec<u8>> {
    let trust = vtium_settings::Trust::running_as(euid);
    let refused = match vtium_settings::inspect(path, &trust) {
        Ok(None) => return None,
        Ok(Some(inspected)) => match inspected.trusted {
            Ok(()) => return Some(inspected.bytes),
            Err(why) => words::trial_without(path.display(), why.reason()),
        },
        Err(_) => words::trial_without(path.display(), words::NOT_READABLE),
    };
    let _ = writeln!(out, "{refused}");
    None
}

/// The installed batch file at `path` as vtium reads it when it runs as
/// `euid`, for the trial's candidate, as [`read_conf`] reads vtium.conf.
///
/// References:
/// - ADR-1205 D4, its note of 2026-11-19: vtium uses the list of a fresh install in place of a batch file it cannot use.
fn read_batch(path: &Path, euid: u32, out: &mut dyn Write) -> Option<Vec<u8>> {
    use crate::batch::Installed;
    match Installed::read(path, euid) {
        Installed::Read(bytes) => Some(bytes),
        Installed::Missing => None,
        Installed::Refused(why) => {
            let _ = writeln!(out, "{}", words::trial_without(path.display(), why));
            None
        }
    }
}

/// The files a draft added before its trial, which nothing running named.
struct Added<'a> {
    fonts: &'a [Staged],
    schemes: &'a [(PathBuf, Vec<u8>)],
    frits: &'a [Staged],
}

impl Added<'_> {
    /// Takes the files back after a trial that ended without k: the
    /// schemes through the held palette folder `schemes_dir` and the frits
    /// through the held frits' directory `frits_dir`. Prints `removed
    /// PATH` for each, or `failed PATH` with the reason.
    fn take_back(
        &self,
        schemes_dir: Option<&schemes::Folder>,
        frits_dir: Option<&FritsDir>,
        out: &mut dyn Write,
    ) {
        let said = |out: &mut dyn Write, path: &Path, removed: io::Result<()>| {
            let _ = match removed {
                Ok(()) => writeln!(out, "removed\t{}", path.display()),
                Err(e) => writeln!(out, "failed\t{}\t{e}", path.display()),
            };
        };
        for font in self.fonts {
            said(out, &font.target, std::fs::remove_file(&font.target));
        }
        for (path, _) in self.schemes {
            let removed = schemes_dir.map_or_else(
                || Err(io::Error::from(io::ErrorKind::NotFound)),
                |held| held.unlink(path),
            );
            said(out, path, removed);
        }
        for frit in self.frits {
            let removed = frits_dir.map_or_else(
                || Err(io::Error::from(io::ErrorKind::NotFound)),
                |held| held.unlink(&frit.target),
            );
            said(out, &frit.target, removed);
        }
    }
}
