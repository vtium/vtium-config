//! The draft and the installed file (ADR-1403 D8): the current draft,
//! made from the installed file when there is none, how it stands against
//! the installed file, the check every change runs, and `install`, which
//! hands the draft and its changes to the active resources to `apply DIR`
//! and keeps the file it replaced in the installed history.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::apply::{Ask, Runner};
use crate::draft::{Accepts, After, FileEdit, Plan, changes};
use crate::outcome::Fail;
use crate::places::Paths;
use crate::store::{Store, hash};

/// The shipped example vtium.conf: the key table's commented lines and the
/// compiled-in flow's sections. vtium installs it as
/// `/etc/vtium/vtium.conf.example`, and vtium-config copies none of it into
/// a draft.
pub const EXAMPLE: &str = include_str!("../../vtium/install/vtium.conf.example");

/// The comment that opens a vtium.conf vtium-config writes from nothing:
/// what the file is, and where every setting is described. A draft made
/// when no vtium.conf is installed is this comment alone, and every change
/// then adds only the lines it sets. The comment is wrapped at 78 columns,
/// as the shipped example's comments are.
pub const HEADER: &str = "\
# This is vtium's configuration file, /etc/vtium/vtium.conf. It holds only
# the settings you change, and vtium uses its default for every other setting.
#
# /etc/vtium/vtium.conf.example describes every setting and shows its default.
# vtium --help lists every setting with a one-line description.

"; // not on screen: the comment at the top of vtium.conf, which a draft's text is compared with

/// vtium's default configuration, as vtium-config writes it: [`HEADER`],
/// `version = 1` and one look, `[look default]`, with no keys, so it sets
/// no key and vtium runs its built-in terminal at every default. The
/// package installs no vtium.conf, so this text is the one source of the
/// default: `new`, `draft new --from empty`, the TUI's configuration made
/// from the defaults and `restore --default` all start from it.
///
/// References:
/// - ADR-1401 D3: vtium runs the built-in default terminal when the file
///   defines no head and no rule.
/// - ADR-1500 D3: the package ships no `/etc/vtium/vtium.conf`.
pub fn default_text() -> String {
    crate::ops::new_text(HEADER)
}

/// How a draft stands against the installed file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// The draft is the installed file.
    Same,
    /// The draft differs by these lines.
    Changed { added: usize, removed: usize },
    /// The installed file is no longer the one the draft was made from.
    Stale { added: usize, removed: usize },
}

impl State {
    /// The words the status line and `flow`'s first line say.
    pub fn words(&self) -> String {
        match *self {
            State::Same => crate::words::SAME_AS_INSTALLED.to_owned(),
            State::Changed { added, removed } => lines(added, removed),
            State::Stale { .. } => crate::words::MADE_BEFORE_CHANGE.to_owned(),
        }
    }

    /// The state's name in `flow --json`.
    pub const fn kind(&self) -> &'static str {
        match self {
            State::Same => "same",
            State::Changed { .. } => "changed",
            State::Stale { .. } => "stale",
        }
    }

    /// The lines added and removed against the installed file.
    pub const fn counts(&self) -> (usize, usize) {
        match *self {
            State::Same => (0, 0),
            State::Changed { added, removed } | State::Stale { added, removed } => (added, removed),
        }
    }
}

/// `3 lines added, 1 removed`, as the confirmations and the state say it.
pub fn lines(added: usize, removed: usize) -> String {
    crate::words::lines_changed(added, removed)
}

/// The lines added to and removed from `old` to make `new`.
pub fn counts(old: &str, new: &str) -> (usize, usize) {
    changes(old, new).iter().fold((0, 0), |(a, r), c| {
        (
            a + usize::from(c.new.is_some()),
            r + usize::from(c.old.is_some()),
        )
    })
}

/// The difference from `old` to `new` as `diff` and `--dry-run` print it:
/// a heading naming each file, then each changed line under the number of
/// its line in `new`, `-` before the line taken out and `+` before the
/// line put in.
pub fn diff(old_name: &str, old: &str, new_name: &str, new: &str) -> String {
    let mut out = format!("--- {old_name}\n+++ {new_name}\n");
    for c in changes(old, new) {
        out.push_str(&format!("{}\n", crate::words::hunk(c.line)));
        if let Some(o) = &c.old {
            out.push_str(&format!("-{o}\n"));
        }
        if let Some(n) = &c.new {
            out.push_str(&format!("+{n}\n"));
        }
    }
    out
}

/// What a command works on: the store, where the installed file is, and
/// the programs the check and the install run.
pub struct Session<'a> {
    pub store: Store,
    pub paths: &'a Paths,
}

/// What `vtium check-config`'s exit status says of a draft.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Verdict {
    /// Exit status 0: the check found no problem.
    Passed,
    /// Exit status [`vtium_settings::CHECK_MISSING_FONTS`]: the only
    /// problems are fonts that a font set needs and this machine lacks.
    MissingFonts,
    /// Any other status, or none, as when the check was killed: the check
    /// found a problem, or could not run.
    #[default]
    Failed,
}

impl Verdict {
    /// The verdict that the exit `status` of `vtium check-config` gives.
    pub fn of(status: std::process::ExitStatus) -> Verdict {
        match status.code() {
            Some(0) => Verdict::Passed,
            Some(code) if code == i32::from(vtium_settings::CHECK_MISSING_FONTS) => {
                Verdict::MissingFonts
            }
            _ => Verdict::Failed,
        }
    }
}

/// What `vtium check-config` found in a draft.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Checked {
    pub verdict: Verdict,
    /// What it counts against the file, its standard error, each line with
    /// the draft's path.
    pub problems: Vec<String>,
    /// What it notes outside the status, its standard output.
    pub notes: Vec<String>,
}

impl Checked {
    /// What the check found, from its verdict and the lines it wrote on
    /// standard error, `stderr`, and on standard output, `stdout`. The
    /// check exits 0 only when it counts no problem, so a line on standard
    /// error after a check that passed is a log line of a part the check
    /// ran, such as the font helper saying that this kernel lacks
    /// landlock. vtium-config keeps such a line among the notes, before
    /// the check's own, and counts no problem.
    pub fn of(verdict: Verdict, stderr: Vec<String>, stdout: Vec<String>) -> Checked {
        if verdict == Verdict::Passed {
            return Checked {
                verdict,
                problems: Vec::new(),
                notes: stderr.into_iter().chain(stdout).collect(),
            };
        }
        Checked {
            verdict,
            problems: stderr,
            notes: stdout,
        }
    }

    /// How many problems the status line counts: each problem line, not
    /// the lines that say what an error drops. Those end with one of
    /// vtium's own words for what an error drops.
    pub fn count(&self) -> usize {
        counted(&self.problems).count()
    }

    /// Whether the check failed only because the draft at `shown` wires no
    /// complete route (ADR-1403 D3). That is the one problem Install lets
    /// the person accept (D8).
    pub fn no_route_only(&self, shown: &str) -> bool {
        self.verdict == Verdict::Failed && only_no_route(&self.problems, shown)
    }

    /// Whether the check passed, or found only fonts that a font set needs
    /// and this machine lacks, which check-config says by its exit status.
    /// check-config's status is not 0 then, for scripts and CI, but
    /// vtium-config installs and saves such a draft, and shows the
    /// warnings, because vtium draws the set without the font.
    ///
    /// References:
    /// - ADR-1204 D7: check-config names each missing font.
    pub fn clears(&self) -> bool {
        matches!(self.verdict, Verdict::Passed | Verdict::MissingFonts)
    }
}

/// The problem lines the status line counts: every line but those that say
/// what an error drops.
fn counted<S: AsRef<str>>(lines: &[S]) -> impl Iterator<Item = &str> {
    lines.iter().map(AsRef::as_ref).filter(|l| !drops(l))
}

/// Whether the check's `line` says what the error before it drops, in one
/// of vtium's own sentences for that, rather than a problem of its own.
pub fn drops(line: &str) -> bool {
    vtium_settings::Drops::ALL
        .iter()
        .any(|d| line.ends_with(&d.to_string()))
}

/// Whether the one problem among `lines`, which `vtium check-config` wrote
/// of the file at `shown`, is that the file wires no complete route. That
/// line names the file and no line of it (ADR-1403 D3). Any other problem,
/// or a second one, makes this false.
pub fn only_no_route<S: AsRef<str>>(lines: &[S], shown: &str) -> bool {
    let mut problems = counted(lines);
    let (Some(line), None) = (problems.next(), problems.next()) else {
        return false;
    };
    line.strip_prefix(shown)
        .and_then(|rest| rest.strip_prefix(": "))
        .is_some_and(says_no_route)
}

/// Whether `message` is one of vtium's own messages for a configuration
/// that wires no complete route, whatever display, head or rule number it
/// names. Each message's shape is read from vtium-settings, so the two
/// never drift apart.
pub fn says_no_route(message: &str) -> bool {
    use vtium_settings::{Missing, Quoted};
    const NUMBER: usize = 918_273_645;
    let hole = Quoted::path(Path::new("\u{1}"));
    let shown_hole = hole.to_string();
    let shapes = [
        Missing::NoDisplay {
            display: hole.clone(),
            rule: Some(NUMBER),
        },
        Missing::NoDisplay {
            display: hole.clone(),
            rule: None,
        },
        Missing::NoKeyboard {
            head: hole.clone(),
            display: hole.clone(),
        },
        Missing::Isolated { head: hole.clone() },
        Missing::NoDisplayRule,
        Missing::NoKeyboardRule {
            head: hole,
            rule: NUMBER,
        },
    ];
    shapes.iter().any(|shape| {
        let shape = shape.to_string().replace(&NUMBER.to_string(), &shown_hole);
        fits(
            message,
            &shape.split(shown_hole.as_str()).collect::<Vec<_>>(),
        )
    })
}

/// Whether `message` is `words` with some text, at least one character,
/// in each gap between them.
fn fits(message: &str, words: &[&str]) -> bool {
    if let [whole] = words {
        return message == *whole;
    }
    let [first, middle @ .., last] = words else {
        return false;
    };
    let Some(mut rest) = message.strip_prefix(first) else {
        return false;
    };
    for word in middle {
        let found = rest
            .char_indices()
            .skip(1)
            .find_map(|(i, _)| rest.get(i..)?.strip_prefix(word));
        let Some(after) = found else {
            return false;
        };
        rest = after;
    }
    rest.len() > last.len() && rest.ends_with(last)
}

impl Session<'_> {
    /// The installed vtium.conf's path.
    pub fn installed_path(&self) -> PathBuf {
        self.paths.configdir.join("vtium.conf")
    }

    /// The installed vtium.conf's text, `None` when none is installed.
    pub fn installed(&self) -> Result<Option<String>, Fail> {
        crate::places::read_conf(&self.installed_path()).map_err(Fail::File)
    }

    /// The current draft's name and text. When the settings name no draft,
    /// or one that is gone, vtium-config makes one from the installed file,
    /// or from [`HEADER`] alone when none is installed, named for the
    /// machine's hostname with an increment so nothing is overwritten, and
    /// records its base.
    pub fn current(&self) -> Result<(String, String), Fail> {
        let settings = self.store.settings()?;
        if let Some(name) = settings.draft
            && let Some(text) = self.store.read_draft(&name)?
        {
            self.seen(&name)?;
            return Ok((name, text));
        }
        let name = self.store.free_name(&crate::store::hostname())?;
        let text = self.make(&name, From::Installed)?;
        Ok((name, text))
    }

    /// The current draft's name and text, as [`Session::current`] gives
    /// them, with each old spelling of vtium.conf's words written as the
    /// new one, such as `[head NAME]` as `[display-group NAME]`. Where that
    /// changes the text, the draft is written first. `install` installs
    /// this text, so the draft and the installed file agree, as after the
    /// TUI's Save.
    ///
    /// References:
    /// - ADR-1520 D8, "The migration": vtium-config's Save writes the new
    ///   spelling over the old one.
    /// - ADR-1407 D1, "The same operation reads the same in both": `install`
    ///   and [Ctrl+S] Save change a draft the same way.
    pub fn current_respelled(&self) -> Result<(String, String), Fail> {
        let (name, text) = self.current()?;
        let new = vtium_settings::respell(&text);
        if new != text {
            self.store.write_draft(&name, &new)?;
        }
        Ok((name, new))
    }

    /// Makes the draft `name` from `from`, records its base and makes it
    /// current; returns its text.
    pub fn make(&self, name: &str, from: From) -> Result<String, Fail> {
        let installed = self.installed()?;
        let from_draft = match &from {
            From::Draft(other) => Some(other.clone()),
            _ => None,
        };
        // a copy of a draft takes its changes to the active resources
        // along, with the record of which a pick made, and any other new
        // draft has none
        let (text, changes, picked) = match from {
            From::Installed => (
                installed.clone().unwrap_or_else(|| HEADER.to_owned()),
                crate::batch::Changes::default(),
                std::collections::BTreeSet::new(),
            ),
            From::Empty => (
                default_text(),
                crate::batch::Changes::default(),
                std::collections::BTreeSet::new(),
            ),
            From::Draft(other) => (
                self.store
                    .read_draft(&other)?
                    .ok_or_else(|| Fail::Usage(crate::words::no_draft(&other)))?,
                self.store.batch_changes(&other)?,
                self.store.picked(&other)?,
            ),
        };
        self.store.write_draft(name, &text)?;
        self.store.set_batch_changes(name, &changes)?;
        self.store.set_picked(name, &picked)?;
        // a copy of a draft takes its font set and color scheme changes
        // along too
        match &from_draft {
            Some(other) => {
                self.store.copy_frits(other, name)?;
                self.store.copy_schemes(other, name)?;
            }
            None => {
                self.store.drop_frits(name)?;
                self.store.drop_schemes(name)?;
            }
        }
        self.store
            .set_base(name, installed.as_deref().map(str::as_bytes))?;
        self.store.set_current(Some(name))?;
        Ok(text)
    }

    /// Records the installed file as the base of the draft `name` when it
    /// has none, the first time vtium-config sees it, as a draft copied in
    /// from another machine: an edit made to the installed file after that
    /// makes the draft stale, and install refuses it.
    pub fn seen(&self, name: &str) -> Result<(), Fail> {
        if self.store.base(name)?.is_none() {
            let installed = self.installed()?;
            self.store
                .set_base(name, installed.as_deref().map(str::as_bytes))?;
        }
        Ok(())
    }

    /// How the draft `name`, `text`, stands against the installed file.
    pub fn state(&self, name: &str, text: &str) -> Result<State, Fail> {
        let installed = self.installed()?;
        let (added, removed) = counts(installed.as_deref().unwrap_or_default(), text);
        if self.stale(name, installed.as_deref())? {
            return Ok(State::Stale { added, removed });
        }
        Ok(if added == 0 && removed == 0 {
            State::Same
        } else {
            State::Changed { added, removed }
        })
    }

    /// Whether the installed file `installed` is no longer the draft
    /// `name`'s base. A draft with no recorded base, such as one copied in
    /// from another machine, takes the installed file as its base. A
    /// missing installed file is no change on disk, since installing the
    /// draft then overwrites nothing.
    ///
    /// References:
    /// - ADR-1403 D8, "When the installed file changed on disk": a missing installed file is no conflict.
    fn stale(&self, name: &str, installed: Option<&str>) -> Result<bool, Fail> {
        let Some(installed) = installed else {
            return Ok(false);
        };
        Ok(match self.store.base(name)? {
            Some(base) => base != Some(hash(installed.as_bytes())),
            None => false,
        })
    }

    /// The batch file an install writes, which lists the active resources
    /// ([`crate::batch::batch_file`]).
    pub fn batch_file(&self) -> PathBuf {
        crate::batch::batch_file(&self.paths.targets())
    }

    /// The installed batch file, as vtium reads it
    /// ([`crate::batch::Installed::read`]): under the trust that the
    /// console that reads it runs with, root for the system's directories.
    pub fn installed_batch(&self) -> crate::batch::Installed {
        let euid = crate::batch::rule_user(&self.paths.targets(), &self.paths.sudo);
        crate::batch::Installed::read(&self.batch_file(), euid)
    }

    /// The edit an install of the draft `name` makes to the batch file:
    /// the draft's changes to the active resources applied to the
    /// installed batch file, or to the list of a fresh install when vtium
    /// reads no batch file ([`crate::batch::applied`]). A batch file that
    /// vtium refuses is replaced, and none of its lines is kept, since
    /// someone other than root could have written them. `None` when the
    /// draft changes nothing there, so the install leaves the batch file
    /// alone.
    pub fn batch_edit(&self, name: &str) -> Result<Option<FileEdit>, Fail> {
        self.batch_edit_for(&self.store.batch_changes(name)?)
    }

    fn batch_edit_for(&self, changes: &crate::batch::Changes) -> Result<Option<FileEdit>, Fail> {
        use crate::batch::Installed;
        if changes.is_empty() {
            return Ok(None);
        }
        let path = self.batch_file();
        let installed = self.installed_batch();
        let text = installed.text(&path).map_err(Fail::Check)?;
        let Some(new) = crate::batch::applied(text, &crate::batch::start(self.paths), changes)
        else {
            return Ok(None);
        };
        // the file the install replaces, as apply finds it, for the check
        // that it has not changed since
        let old = match &installed {
            Installed::Missing => None,
            Installed::Read(_) => text.map(str::to_owned),
            Installed::Refused(why) => crate::places::read_conf(&path)
                .map_err(|e| Fail::File(crate::words::cannot_replace(why, &e)))?,
        };
        Ok(Some(FileEdit { path, old, new }))
    }

    /// The fonts of the person's own that the draft installs as
    /// system fonts, each read again now, so the install copies the font
    /// as it is at Save. A font already installed with the same bytes needs
    /// no copy and is left out. A font that can no longer be read, or that
    /// would now go to another path than the one the draft activates,
    /// refuses the install with the reason.
    ///
    /// References:
    /// - ADR-1205 D5, its note of 2026-11-28: the install of a font of the person's own travels with the draft that activates it.
    fn system_fonts(
        &self,
        changes: &crate::batch::Changes,
    ) -> Result<Vec<crate::apply::SystemFont>, Fail> {
        use crate::apply::{Placement, SystemFont};
        let targets = self.paths.targets();
        let mut fonts = Vec::new();
        for (source, target) in changes.installs() {
            let font = SystemFont::read(source, &targets)
                .map_err(|why| Fail::Check(crate::words::install_refused(&why)))?;
            if font.target != target {
                return Err(Fail::Check(crate::words::install_moved(
                    &source.display().to_string(),
                    &target.display().to_string(),
                    &font.target.display().to_string(),
                )));
            }
            if font.placement() != Placement::Identical {
                fonts.push(font);
            }
        }
        Ok(fonts)
    }

    /// Takes the installed changes out of the draft. Leaves the file alone when it holds only changes that came in during Save.
    fn settle_batch(&self, name: &str, applied: &crate::batch::Changes) -> Result<(), Fail> {
        let mut changes = self.store.batch_changes(name)?;
        if changes.is_empty() {
            return Ok(());
        }
        let before = changes.len();
        changes.settle(
            applied,
            &self
                .installed_batch()
                .base(&crate::batch::start(self.paths)),
        );
        if changes.len() < before {
            self.store.set_batch_changes(name, &changes)?;
        }
        Ok(())
    }

    /// The draft `name`'s font set changes against the frits installed in
    /// the frits' directory, as [`frit_changes`] counts them.
    pub fn frit_changes(&self, name: &str) -> Result<(Vec<FritChange>, Vec<String>), Fail> {
        let folder = self.store.frit_changes(name)?;
        if folder.kept.is_empty() && folder.removed.is_empty() {
            return Ok((Vec::new(), Vec::new()));
        }
        let frits = self
            .paths
            .frits
            .as_ref()
            .map_err(|e| Fail::File(e.clone()))?;
        Ok(frit_changes(name, &folder, frits, |path| {
            std::fs::read(path).ok()
        }))
    }

    /// The problems of the draft `name`'s font set folder: each entry that
    /// is no font set change, and each frit there that the frit reader
    /// refuses, by its path, as the glyph helper reads it. Install refuses
    /// the draft while one is there.
    pub fn frit_problems(&self, name: &str) -> Result<Vec<String>, Fail> {
        let folder = self.store.frit_changes(name)?;
        let dir = self.store.frits_path(name)?;
        let mut problems = folder.problems;
        for (frit, text) in &folder.kept {
            let path = dir.join(format!("{frit}.vtfrit"));
            if let Err(e) = crate::frit::Frit::parse(text.as_bytes(), &path, frit) {
                problems.push(match e.line {
                    0 => format!("{}: {}", path.display(), e.why),
                    n => format!("{}:{n}: {}", path.display(), e.why),
                });
            }
        }
        Ok(problems)
    }

    /// Takes out of the draft `name`'s folder each font set change that the
    /// system now matches, as after an install: what is left is what an
    /// install still has to do.
    pub fn settle_frits(&self, name: &str) -> Result<(), Fail> {
        let folder = self.store.frit_changes(name)?;
        if folder.kept.is_empty() && folder.removed.is_empty() {
            return Ok(());
        }
        let Ok(frits) = &self.paths.frits else {
            return Ok(());
        };
        for (frit, text) in &folder.kept {
            if std::fs::read(frits.join(format!("{frit}.vtfrit")))
                .ok()
                .as_deref()
                == Some(text.as_bytes())
            {
                self.store.forget_frit(name, frit)?;
            }
        }
        for frit in &folder.removed {
            if !frits.join(format!("{frit}.vtfrit")).exists() {
                self.store.forget_frit(name, frit)?;
            }
        }
        Ok(())
    }

    /// How many changes wait beside the draft `name`: to the active
    /// resources, to its font sets and to its color schemes.
    pub fn beside(&self, name: &str) -> Result<Beside, Fail> {
        Ok(Beside {
            batch: self.store.batch_changes(name)?.len(),
            frits: self.frit_changes(name)?.0.len(),
            schemes: self.scheme_changes(name)?.len(),
        })
    }

    /// The lines a command prints after it changes the draft `name`, whose
    /// text is now `text` and which `checked` judged: what the check finds,
    /// then the draft's state line.
    pub fn report(&self, name: &str, text: &str, checked: &Checked) -> Result<Vec<String>, Fail> {
        let state = self.state(name, text)?;
        let mut lines: Vec<String> = checked
            .problems
            .iter()
            .chain(&checked.notes)
            .cloned()
            .collect();
        lines.push(crate::flowmodel::state_line(
            name,
            &state,
            self.beside(name)?,
            checked.count(),
        ));
        Ok(lines)
    }

    /// Runs `vtium check-config` on `text`, a copy of the draft `name` at
    /// `shown`, against the configuration directory, with the font set and
    /// color scheme changes the install makes ([`Session::frit_changes`],
    /// [`Session::scheme_changes`]); each line it prints names `shown`. A
    /// frit or a scheme the draft's folder adds or replaces is passed as
    /// its file in the folder, so the check reads the draft's text. A
    /// removal that removes nothing, and a frit or a scheme whose text is
    /// the installed one's, are no change and pass nothing, so the check's
    /// verdict on them is the verdict on the installed files. A console
    /// that cannot be started is exit 5's failure.
    ///
    /// References:
    /// - ADR-1403 D8, "A draft's font set changes": one `--with-frit` for each frit the folder adds or replaces, and one `--without-frit` for each frit it removes, and the same for color schemes with `--with-palette` and `--without-palette`.
    /// - ADR-1205 D4, "An upgrade activates what the package newly ships": one `--with-active` for each resource the draft activates.
    pub fn check(&self, name: &str, text: &str, shown: &Path) -> Result<Checked, Fail> {
        let copy = crate::apply::Copy::new("vtium.conf", text.as_bytes()).map_err(Fail::File)?;
        let (changes, _) = self.frit_changes(name)?;
        let dir = self.store.frits_path(name)?;
        let schemes = self.scheme_changes(name)?;
        let schemes_dir = self.store.schemes_path(name)?;
        let could_not_run = |e| {
            Fail::File(crate::words::check_could_not_run(
                self.paths.vtium.to_string_lossy(),
                e,
            ))
        };
        let vtium = crate::host::program(&self.paths.vtium).map_err(could_not_run)?;
        let mut command = std::process::Command::new(vtium);
        command
            .arg("check-config")
            .arg("--configdir")
            .arg(&self.paths.configdir);
        for change in &changes {
            if change.new.is_some() {
                command
                    .arg("--with-frit")
                    .arg(dir.join(format!("{}.vtfrit", change.name)));
            } else {
                command.arg("--without-frit").arg(&change.name);
            }
        }
        for change in &schemes {
            if change.new.is_some() {
                command
                    .arg("--with-palette")
                    .arg(crate::schemes::file(&schemes_dir, &change.name));
            } else {
                command.arg("--without-palette").arg(&change.name);
            }
        }
        // a resource the draft activates counts as active, so a look whose
        // shader the draft activates is checked as it will draw
        for (path, change) in self.store.batch_changes(name)?.iter() {
            if change == crate::batch::Change::Activate {
                command.arg("--with-active").arg(path);
            }
        }
        let ran = command
            .arg(&copy.path)
            .stdin(std::process::Stdio::null())
            .output()
            .map_err(could_not_run)?;
        let copied = copy.path.to_string_lossy().into_owned();
        let shown = shown.to_string_lossy();
        let lines = |bytes: &[u8]| -> Vec<String> {
            String::from_utf8_lossy(bytes)
                .lines()
                .map(|l| l.replace(&copied, &shown))
                .collect()
        };
        Ok(Checked::of(
            Verdict::of(ran.status),
            lines(&ran.stderr),
            lines(&ran.stdout),
        ))
    }

    /// Readies the draft `name`, `text`, for an install: refuses it when
    /// the installed file changed since its base (exit 3) or the check
    /// fails (exit 1), printing what the check found. A draft whose only
    /// problem is that it wires no complete route is readied with the
    /// plan accepting [`Accepts::NoRoute`], which the caller installs only
    /// after the person's yes to that one problem in Save's review
    /// ([`Unrouted::Install`]). The plan writes vtium.conf when
    /// the draft differs from it, the batch file when the draft changes
    /// the active resources ([`Session::batch_edit`]), and each font set
    /// and color scheme the draft adds, replaces or removes. A color scheme
    /// that vtium's strict reader refuses, or a removal of one that the
    /// draft's vtium.conf still names, refuses the draft (exit 1). A draft
    /// that is the installed file already and changes nothing else is
    /// what `unchanged` says: with [`Unchanged::Skip`], `None`, and the
    /// installed file then becomes its base; with [`Unchanged::Again`], a
    /// plan that writes vtium.conf again, as Save in the TUI installs it.
    ///
    /// With [`Over::Overwrite`], it readies a draft made before the
    /// installed file changed, as `install --overwrite` does, in place of
    /// refusing it. The plan still carries the installed file as
    /// vtium-config read it now, so the privileged step refuses a file that
    /// changes again before it runs. With `anyway`, the person's yes to
    /// the one question, in Save or at an install, or an install with
    /// `--force`, a draft the check refuses is readied too, with the plan
    /// accepting [`Accepts::Problems`]; every other refusal stands.
    ///
    /// References:
    /// - ADR-1403 D8: Install asks before it installs a draft with no complete route.
    /// - ADR-1403 D8, "When the installed file changed on disk": `vtium config install --overwrite` installs the draft over a file changed on disk.
    /// - ADR-1403 D8, its note of 2026-11-28: Save anyway accepts what the check refuses, and nothing else.
    /// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 19: every check asks the one question, and `--force` answers it.
    pub fn prepare_over(
        &self,
        name: &str,
        text: &str,
        over: Over,
        unchanged: Unchanged,
        anyway: bool,
        out: &mut dyn Write,
    ) -> Result<Option<Ready>, Fail> {
        let installed = self.installed()?;
        if over == Over::Refuse && self.stale(name, installed.as_deref())? {
            return Err(Fail::Changed(crate::words::changed_since_draft(
                self.installed_path().display(),
                name,
            )));
        }
        let (frits, notes) = self.frit_changes(name)?;
        // the privileged step refuses to remove a frit that the vtium.conf
        // it installs still names. The console's check refuses a font-name
        // that names a frit the draft removes too, but only by its line, so
        // the install refuses that removal first, in the privileged step's
        // own words, which name the frit and the setting
        for removal in frits.iter().filter(|c| c.new.is_none()) {
            if let Some(by) = crate::apply::naming(
                vtium_settings::keys::FONT_NAME.name,
                &removal.name,
                Some(text),
            ) {
                return Err(Fail::Check(crate::words::not_removed_in_use(
                    removal.path.display(),
                    &by,
                )));
            }
        }
        let shown = self.store.draft_path(name)?;
        let checked = self.check(name, text, &shown)?;
        for line in checked.problems.iter().chain(&checked.notes) {
            let _ = writeln!(out, "{line}");
        }
        let folder = self.frit_problems(name)?;
        for line in &folder {
            let _ = writeln!(out, "{line}");
        }
        if !folder.is_empty() {
            return Err(Fail::Check(crate::words::font_set_folder_refused(name)));
        }
        let schemes = self.scheme_changes(name)?;
        let refused = self.scheme_problems(name, text)?;
        for line in &refused {
            let _ = writeln!(out, "{line}");
        }
        if !refused.is_empty() {
            return Err(Fail::Check(crate::words::scheme_refused(name)));
        }
        let accepts = if checked.clears() {
            Accepts::Nothing
        } else if anyway {
            Accepts::Problems
        } else if checked.no_route_only(&shown.to_string_lossy()) {
            Accepts::NoRoute
        } else {
            return Err(Fail::Check(crate::words::problems_force(name)));
        };
        // A command can change the draft during Save. The batch file, font copies, and cleanup all use the same list.
        let changes = self.store.batch_changes(name)?;
        let batch = self.batch_edit_for(&changes)?;
        if batch.is_some()
            && let crate::batch::Installed::Refused(why) = self.installed_batch()
        {
            let _ = writeln!(out, "{}", crate::words::batch_replaced(&why, name));
        }
        for line in &notes {
            let _ = writeln!(out, "{line}");
        }
        // the frits' paths come from the installed frits' directory, so a
        // draft that also moves that directory installs the move first
        let key = vtium_settings::keys::FONT_FRITS.name;
        if !frits.is_empty()
            && vtium_settings::setting(text, key)
                != installed
                    .as_deref()
                    .and_then(|i| vtium_settings::setting(i, key))
        {
            return Err(Fail::Check(crate::words::install_refused(
                crate::apply::words::FRITS_MOVE_FIRST,
            )));
        }
        let system_fonts = self.system_fonts(&changes)?;
        let same = installed.as_deref() == Some(text);
        let nothing = same
            && batch.is_none()
            && frits.is_empty()
            && schemes.is_empty()
            && system_fonts.is_empty();
        if nothing && unchanged == Unchanged::Skip {
            let _ = writeln!(out, "{}", crate::words::nothing_to_install(name));
            self.store.set_base(name, Some(text.as_bytes()))?;
            self.settle_batch(name, &changes)?;
            self.settle_frits(name)?;
            self.settle_schemes(name)?;
            return Ok(None);
        }
        // the color schemes, the frits and the batch file go first, so the
        // batch file never activates a scheme that is not there yet and
        // the vtium.conf that follows them never names a frit or a
        // resource that is not there yet, and the removals go last, once
        // vtium.conf no longer needs them
        let (kept, removed): (Vec<FritChange>, Vec<FritChange>) =
            frits.into_iter().partition(|c| c.new.is_some());
        let kept = kept.into_iter().map(|c| FileEdit {
            path: c.path,
            old: c.old.map(|b| String::from_utf8_lossy(&b).into_owned()),
            new: c.new.unwrap_or_default(),
        });
        let (kept_schemes, removed_schemes): (Vec<_>, Vec<_>) =
            schemes.into_iter().partition(|c| c.new.is_some());
        let kept_schemes = kept_schemes.into_iter().map(|c| FileEdit {
            path: c.path,
            old: c.old.map(|b| String::from_utf8_lossy(&b).into_owned()),
            new: c.new.unwrap_or_default(),
        });
        let removals = removed
            .into_iter()
            .map(|c| crate::draft::Removal {
                path: c.path,
                old: c.old.unwrap_or_default(),
            })
            .chain(removed_schemes.into_iter().map(|c| crate::draft::Removal {
                path: c.path,
                old: c.old.unwrap_or_default(),
            }))
            .collect();
        // a save with nothing changed writes vtium.conf again, so it is a
        // real install, which the privileged step checks and writes
        let conf = (!same || nothing).then(|| FileEdit {
            path: self.installed_path(),
            old: installed.clone(),
            new: text.to_owned(),
        });
        Ok(Some(Ready {
            changes,
            plan: Plan {
                files: kept_schemes.chain(kept).chain(batch).chain(conf).collect(),
                removals,
                system_fonts,
                accepts,
                after: After::Caller,
                reviewed: None,
                away: false,
            },
            replaced: if same { None } else { installed },
            conf: !same || nothing,
        }))
    }

    /// Hands `plan` to the privileged step, `apply DIR`, through `run`:
    /// through sudo for the system's directories, as the user for others,
    /// and as root, a child of root's own with its draft in a directory
    /// of root's own ([`crate::apply::RootDraft`]). sudo's own refusal is
    /// exit 4; `apply`'s is [`classify`]'s.
    pub fn put(&self, plan: &Plan, run: Runner<'_>, out: &mut dyn Write) -> Result<(), Fail> {
        self.put_as(rustix::process::geteuid().is_root(), plan, run, out)
    }

    /// [`Session::put`], with `root` whether it runs as root.
    fn put_as(
        &self,
        root: bool,
        plan: &Plan,
        run: Runner<'_>,
        out: &mut dyn Write,
    ) -> Result<(), Fail> {
        let targets = self.paths.targets();
        let program =
            crate::places::this_program().unwrap_or_else(|| PathBuf::from("vtium-config"));
        // root's draft goes once apply has run, whatever it did
        let root_draft = root
            .then(|| crate::apply::RootDraft::install(plan, &targets))
            .transpose()
            .map_err(Fail::Check)?;
        let (argv, sudo) = if let Some(draft) = &root_draft {
            (draft.argv(&program), false)
        } else {
            let bundle = crate::apply::write_draft(&self.store.bundles(), plan, &targets)
                .map_err(|e| Fail::File(format!("{}: {e}", self.store.bundles().display())))?;
            let route = crate::apply::route(&targets, &self.paths.sudo);
            let sudo = matches!(route, crate::apply::Route::Sudo(_));
            (
                crate::apply::save_argv(&route, &program, &targets, &bundle),
                sudo,
            )
        };
        let shown = argv
            .first()
            .map(|a| a.to_string_lossy().into_owned())
            .unwrap_or_default();
        match run(&argv) {
            Ok((ok, said)) => {
                let _ = write!(out, "{said}");
                if ok {
                    Ok(())
                } else {
                    Err(classify(&said, sudo))
                }
            }
            Err(e) if sudo => Err(Fail::Privilege(crate::words::cannot_run_sudo(&shown, &e))),
            Err(e) => Err(Fail::File(format!("{shown}: {e}"))),
        }
    }

    /// Saves `replaced`, the installed vtium.conf that an install of the
    /// draft `name` replaces, in the installed history, before the
    /// privileged step writes anything. `Err` says why History cannot keep
    /// it, and the install then installs nothing.
    fn keep_replaced(&self, name: &str, replaced: &str) -> Result<PathBuf, Fail> {
        let target = self.installed_path();
        self.store
            .save_history(name, replaced, &target)
            .map_err(|f| Fail::File(crate::words::not_kept(target.display(), f.text())))
    }

    /// Records the install of `text` from draft `name`. History already holds the replaced file at `kept`. This prints its path and removes old files past the limit.
    ///
    /// The installed file becomes the base. Only the resource changes that [`Ready::changes`] names can leave the draft. An error says which records failed after the files were installed.
    pub fn finish(
        &self,
        name: &str,
        text: &str,
        changes: &crate::batch::Changes,
        kept: Option<&Path>,
        out: &mut dyn Write,
    ) -> Result<(), Fail> {
        let recorded = (|| {
            if let Some(kept) = kept {
                let _ = writeln!(out, "{}", crate::words::kept(kept.display()));
                let keep = self.store.settings()?.history;
                self.store.prune_history(&self.installed_path(), keep)?;
            }
            self.store.set_base(name, Some(text.as_bytes()))?;
            self.settle_batch(name, changes)?;
            self.settle_frits(name)?;
            self.settle_schemes(name)
        })();
        recorded.map_err(|f| {
            Fail::File(crate::words::unrecorded(
                self.installed_path().display(),
                f.text(),
            ))
        })?;
        let _ = writeln!(out, "{}", crate::words::installed_draft(name));
        Ok(())
    }

    /// The route of the step after an install (ADR-1201 D5), the one that
    /// ran `apply DIR`: sudo for a user who installs the system's files,
    /// nothing for root, and `None` for other directories, whose vtium.conf
    /// no vtium on a VT reads.
    pub fn via(&self) -> Option<Vec<OsString>> {
        let targets = self.paths.targets();
        if targets.configdir != crate::apply::Targets::system().configdir {
            return None;
        }
        if rustix::process::geteuid().is_root() {
            return Some(Vec::new());
        }
        match crate::apply::route(&targets, &self.paths.sudo) {
            crate::apply::Route::Sudo(sudo) => Some(vec![sudo]),
            crate::apply::Route::User => None,
        }
    }

    /// After an install wrote `text` as vtium.conf and each running vtium
    /// answered the reload as `reloaded` says: for the system's
    /// vtium.conf, says what each reload did, enables vtium on the VTs its
    /// heads name, and offers the start and the restart that apply it,
    /// through `run` and `ask` ([`crate::vts::reach`]); `None` for other
    /// directories.
    pub fn after(
        &self,
        text: &str,
        reloaded: BTreeMap<u16, crate::vts::Reload>,
        run: Runner<'_>,
        ask: Option<Ask<'_>>,
        out: &mut dyn Write,
    ) -> Option<crate::vts::Outcome> {
        let via = self.via()?;
        Some(crate::vts::reach(
            text,
            &self.paths.vtium,
            &crate::vts::Route::same(&via),
            reloaded,
            run,
            ask,
            out,
        ))
    }

    /// Installs the draft `name`, `text`, as `vtium config install` does:
    /// [`Session::prepare_over`], then for a draft that wires no complete route
    /// what `unrouted` says, then [`Session::put`] through `run`, then
    /// [`Session::finish`], then [`Session::after`], which asks through
    /// `ask` whether to start and restart vtium, and with no `ask` prints
    /// the commands that would.
    pub fn install(
        &self,
        name: &str,
        text: &str,
        unrouted: Unrouted,
        run: Runner<'_>,
        ask: Option<Ask<'_>>,
        out: &mut dyn Write,
    ) -> Result<(), Fail> {
        self.install_over(name, text, Over::Refuse, unrouted, run, ask, out)
    }

    /// [`Session::install`], readied as [`Session::prepare_over`] readies
    /// it: with [`Over::Overwrite`], over a file changed on disk, which the
    /// installed history then keeps as it keeps every file an install
    /// replaces.
    #[expect(
        clippy::too_many_arguments,
        reason = "install's arguments, and the one choice install --overwrite adds"
    )]
    pub fn install_over(
        &self,
        name: &str,
        text: &str,
        over: Over,
        unrouted: Unrouted,
        run: Runner<'_>,
        ask: Option<Ask<'_>>,
        out: &mut dyn Write,
    ) -> Result<(), Fail> {
        // the command saves away from the console where its session runs
        // on no console of vtium, as over ssh
        let away = !crate::apply::runs_at_console();
        match self.install_after(
            name,
            text,
            over,
            (Unchanged::Skip, away),
            unrouted,
            After::Caller,
            run,
            ask,
            out,
        )? {
            None => Ok(()),
            Some(unrecorded) => Err(unrecorded),
        }
    }

    /// [`Session::install_over`], with `after` the person's answer to
    /// Save's question in the TUI, which the install bundle records, so
    /// the privileged step itself takes the step on the VTs and this one
    /// takes none, and with `unchanged` what Save does with a draft that
    /// changes nothing ([`Unchanged`]) and whether the person saves away
    /// from the console ([`Plan::away`]). With [`After::Caller`] and
    /// [`Unchanged::Skip`] it is [`Session::install_over`].
    ///
    /// `Ok` means the files are installed, or there was nothing to
    /// install. `Some` then holds why the records after the install
    /// ([`Session::finish`]) could not be kept: the console's files
    /// changed all the same, so a caller reports the install as made, with
    /// that failure beside it, and the step on the VTs still runs.
    #[expect(
        clippy::too_many_arguments,
        reason = "install_over's arguments, the answer Save asked for, and what Save does with nothing changed"
    )]
    pub fn install_after(
        &self,
        name: &str,
        text: &str,
        over: Over,
        (unchanged, away): (Unchanged, bool),
        unrouted: Unrouted,
        after: After,
        run: Runner<'_>,
        ask: Option<Ask<'_>>,
        out: &mut dyn Write,
    ) -> Result<Option<Fail>, Fail> {
        let anyway = matches!(unrouted, Unrouted::Anyway);
        let Some(mut ready) = self.prepare_over(name, text, over, unchanged, anyway, out)? else {
            return Ok(None);
        };
        ready.plan.after = after;
        ready.plan.away = away;
        if ready.plan.accepts == Accepts::NoRoute && matches!(unrouted, Unrouted::Refuse) {
            return Err(Fail::Check(crate::words::no_route_force()));
        }
        // History keeps the file the install replaces before the
        // privileged step writes anything, so a file it replaces, an edit
        // made in another editor among them, is never lost, and an install
        // whose file History cannot keep installs nothing
        let kept = ready
            .replaced
            .as_deref()
            .map(|replaced| self.keep_replaced(name, replaced))
            .transpose()?;
        // the privileged step asks each running vtium to reload, and says
        // what each answered in lines that the step after it reads back
        let mut put = Vec::new();
        let wrote = self.put(&ready.plan, &mut *run, &mut Tee(&mut put, out));
        if let Err(f) = wrote {
            // a file that is still installed is no file the install
            // replaced, so History does not keep it
            if let (Some(path), Some(replaced)) = (&kept, ready.replaced.as_deref())
                && self.installed().ok().flatten().as_deref() == Some(replaced)
            {
                let _ = self.store.drop_snapshot(path);
            }
            return Err(f);
        }
        let unrecorded = self
            .finish(name, text, &ready.changes, kept.as_deref(), out)
            .err();
        // the bundle that records Save's answer had the privileged step
        // take the step on the VTs
        if ready.reloads() && after == After::Caller {
            let said = String::from_utf8_lossy(&put);
            let reloaded = crate::vts::Outcome::read(&said, text)
                .map(|o| o.reloaded)
                .unwrap_or_default();
            self.after(text, reloaded, run, ask, out);
        }
        Ok(unrecorded)
    }
}

/// One font set change of a draft against the installed frits
/// ([`Session::frit_changes`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FritChange {
    /// The frit's name.
    pub name: String,
    /// Its file in the frits' directory, which the install writes or
    /// removes.
    pub path: PathBuf,
    /// The installed frit's bytes, `None` for a frit the draft adds.
    pub old: Option<Vec<u8>>,
    /// The frit's text after the install, `None` for a removal.
    pub new: Option<String>,
}

impl FritChange {
    /// What the change does to the installed frits.
    pub const fn edit(&self) -> FritEdit {
        match (&self.old, &self.new) {
            (_, None) => FritEdit::Remove,
            (None, Some(_)) => FritEdit::Add,
            (Some(_), Some(_)) => FritEdit::Replace,
        }
    }
}

/// What a font set change does to the installed frits: adds a frit,
/// replaces one, or removes one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FritEdit {
    Add,
    Replace,
    Remove,
}

impl FritEdit {
    /// The change's word, as `flow --json` lists it under `"frits"`.
    pub const fn word(self) -> &'static str {
        match self {
            FritEdit::Add => "add",
            FritEdit::Replace => "replace",
            FritEdit::Remove => "remove",
        }
    }
}

/// The font set changes that the folder `folder` of the draft `name` makes
/// against the frits installed in the frits' directory `frits`, in the
/// order of their names. This one function decides what counts as a
/// change for the check's options, `flow`, `diff`, install and the TUI's
/// status line. `read` gives the bytes of the installed file at a path,
/// `None` when there is none. A frit the folder adds or replaces counts
/// when its text differs from the installed frit's. A removal counts when
/// the frits' directory itself holds the frit, since an install removes
/// nothing from the catalog's category folders. Also the notes on what the
/// folder holds that is no change: each removal that removes nothing.
///
/// References:
/// - ADR-1403 D8, "A draft's font set changes": a frit with the installed text is no change, and a removal of a frit the machine lacks removes nothing.
pub fn frit_changes(
    name: &str,
    folder: &crate::store::FritChanges,
    frits: &Path,
    read: impl Fn(&Path) -> Option<Vec<u8>>,
) -> (Vec<FritChange>, Vec<String>) {
    let installed = |frit: &str| {
        let path = frits.join(format!("{frit}.vtfrit"));
        let old = read(&path);
        (path, old)
    };
    let mut changes = Vec::new();
    let mut notes = Vec::new();
    for (frit, text) in &folder.kept {
        let (path, old) = installed(frit);
        if old.as_deref() == Some(text.as_bytes()) {
            continue;
        }
        changes.push(FritChange {
            name: frit.clone(),
            path,
            old,
            new: Some(text.clone()),
        });
    }
    for frit in &folder.removed {
        match installed(frit) {
            (path, Some(old)) => changes.push(FritChange {
                name: frit.clone(),
                path,
                old: Some(old),
                new: None,
            }),
            (_, None) => notes.push(crate::words::removes_nothing(name, frit)),
        }
    }
    changes.sort_by(|a, b| a.name.cmp(&b.name));
    (changes, notes)
}

/// `2 font set changes`, as the state line counts them.
pub fn frit_count(n: usize) -> String {
    crate::words::font_set_changes(n)
}

/// How many changes wait beside a draft, which its install makes besides
/// writing vtium.conf ([`Session::beside`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Beside {
    /// The changes to the active resources.
    pub batch: usize,
    /// The font set changes.
    pub frits: usize,
    /// The color scheme changes.
    pub schemes: usize,
}

impl Beside {
    /// Whether no change waits beside the draft.
    pub const fn is_empty(&self) -> bool {
        self.batch == 0 && self.frits == 0 && self.schemes == 0
    }

    /// Each kind of change that waits, counted in words, as in
    /// `1 font set change`, in the order the state line gives them.
    pub fn words(&self) -> Vec<String> {
        [
            (self.batch > 0).then(|| crate::batch::resource_changes(self.batch)),
            (self.frits > 0).then(|| frit_count(self.frits)),
            (self.schemes > 0).then(|| crate::schemes::count(self.schemes)),
        ]
        .into_iter()
        .flatten()
        .collect()
    }
}

/// What an install does with a draft made before the installed file
/// changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Over {
    /// Refuses it, exit 3: `vtium config install`.
    Refuse,
    /// Installs it over the file changed on disk: `vtium config install
    /// --overwrite`.
    Overwrite,
}

/// What an install does with a draft that is the installed vtium.conf
/// already and changes nothing else.
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 2: Save opens and saves even when nothing changed since the last save.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unchanged {
    /// Installs nothing, and says so: `vtium config install`.
    Skip,
    /// Installs vtium.conf again through the privileged step, as every
    /// install does: Save in the TUI.
    Again,
}

/// What an install does with a draft whose only problem is that it wires
/// no complete route (ADR-1403 D8), and with a draft the check refuses
/// for any other problem.
pub enum Unrouted {
    /// Installs a draft whose only problem is the missing route: Save in
    /// the TUI, after the person's yes to that one problem.
    Install,
    /// Installs a draft whatever the check reports, because the person
    /// answered yes to the one question, or ran `vtium config install
    /// --force`.
    Anyway,
    /// Installs a draft only where the check passes it, and otherwise
    /// refuses it, exit 1, and says how to install it anyway: an install
    /// with no terminal, and one after an edit that left no problem.
    Refuse,
}

/// A draft the check passed, or found only missing fonts in, or whose
/// problems the plan accepts, ready for the privileged step: the plan it
/// installs and the installed file it replaces.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ready {
    /// The draft's changes the plan applies, including copies that already match.
    pub changes: crate::batch::Changes,
    pub plan: Plan,
    pub replaced: Option<String>,
    /// Whether the plan writes vtium.conf. An install that writes only
    /// font sets, color schemes and the batch file leaves vtium.conf as it
    /// is.
    pub conf: bool,
}

impl Ready {
    /// Whether the install writes something a running vtium reads again
    /// when it reloads: vtium.conf, the batch, a font set or a color
    /// scheme.
    pub fn reloads(&self) -> bool {
        self.conf
            || self.plan.writes_batch()
            || self.plan.font_sets() > 0
            || self.plan.schemes() > 0
    }
}

/// A writer that writes to both of its writers: the second is the one the
/// person reads, and the first keeps a copy.
struct Tee<'a>(&'a mut Vec<u8>, &'a mut dyn Write);

impl Write for Tee<'_> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let n = self.1.write(buf)?;
        self.0.extend_from_slice(buf.get(..n).unwrap_or_default());
        Ok(n)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.1.flush()
    }
}

/// Runs `argv` as a plain child, its standard input the terminal's, so
/// sudo can ask for the password: whether it succeeded, and what it
/// printed.
pub fn run_child(argv: &[OsString]) -> std::io::Result<(bool, String)> {
    let argv = crate::host::argv(argv)?;
    let Some((program, args)) = argv.split_first() else {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            crate::words::NO_INSTALL_COMMAND,
        ));
    };
    let ran = std::process::Command::new(program)
        .args(args)
        .stdin(std::process::Stdio::inherit())
        .output()?;
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&ran.stdout),
        String::from_utf8_lossy(&ran.stderr)
    );
    Ok((ran.status.success(), said))
}

/// What a new draft is made from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum From {
    /// The installed file, or the shipped example when none is installed.
    Installed,
    /// The top level at its defaults and one empty look, as `new` makes.
    Empty,
    /// Another draft.
    Draft(String),
}

/// What a failed `apply DIR` means, from what it and sudo printed: sudo's
/// own refusal, before `apply` ran, is exit 4; an installed file that
/// changed meanwhile is exit 3; a file `apply` could not write is exit 5;
/// a trial that went back, one that vtium refused, and anything else
/// `apply` refused, is the check's, exit 1, each trial's in words of its
/// own.
pub fn classify(said: &str, sudo: bool) -> Fail {
    let apply_ran = said.lines().any(|l| {
        l.starts_with("vtium-config:") || l.starts_with("wrote") || l.starts_with("failed")
    });
    if sudo && !apply_ran {
        return Fail::Privilege(crate::words::SUDO_REFUSED.to_owned());
    }
    if said.contains(crate::apply::words::CHANGED) {
        return Fail::Changed(crate::words::CHANGED_DURING_INSTALL.to_owned());
    }
    if said.lines().any(|l| l.starts_with("failed")) {
        return Fail::File(crate::words::NOT_EVERY_FILE_WRITTEN.to_owned());
    }
    // a trial that went back installed nothing, which is not a refusal,
    // and one that vtium refused says vtium's answer
    match crate::vts::Trial::read(said) {
        Some(trial) if trial.went_back() => Fail::Check(crate::words::trial_went_back(
            trial.vt().unwrap_or_default(),
        )),
        Some(trial @ crate::vts::Trial::Refused(..)) => Fail::Check(crate::words::trial_refused(
            &trial.sentence().unwrap_or_default(),
        )),
        _ => Fail::Check(crate::words::APPLY_REFUSED.to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // the browser demo's kernel has no landlock, so the font helper the
    // check starts logs that line on the check's standard error, while the
    // check finds no problem and exits 0
    #[test]
    fn a_line_a_passed_check_logs_is_a_note_and_not_a_problem() {
        let log = "The font helper runs without its landlock domain, because this kernel was built without landlock. In place of the landlock domain, a seccomp filter refuses the calls for files, signals and ptrace that the domain refuses.";
        let note = "/d/demo.conf: vtium starts with this file as written and shows no notice.";
        let passed = Checked::of(Verdict::Passed, vec![log.to_owned()], vec![note.to_owned()]);
        assert!(passed.problems.is_empty(), "{:?}", passed.problems);
        assert_eq!(passed.count(), 0);
        assert_eq!(passed.notes, [log, note]);
        // a check that failed keeps its standard error as its problems
        let failed = Checked::of(Verdict::Failed, vec![note.to_owned()], Vec::new());
        assert_eq!(failed.problems, [note]);
    }

    // ADR-1403 D8: Install lets the person accept one problem, a missing
    // complete route, and only when it is the check's one problem
    #[test]
    fn only_a_missing_complete_route_is_the_problem_install_may_accept() {
        use vtium_settings::{Missing, Quoted};
        let q = |s: &str| Quoted::path(Path::new(s));
        let each = [
            Missing::NoDisplay {
                display: q("DP-8"),
                rule: Some(12),
            },
            Missing::NoDisplay {
                display: q("HDMI-A-1"),
                rule: None,
            },
            Missing::NoKeyboard {
                head: q("desk"),
                display: q("DP-8"),
            },
            Missing::Isolated { head: q("kiosk") },
            Missing::NoDisplayRule,
            Missing::NoKeyboardRule {
                head: q("desk"),
                rule: 3,
            },
        ];
        for missing in &each {
            let line = format!("/d/desk.conf: {missing}");
            assert!(only_no_route(&[&line], "/d/desk.conf"), "{line}");
            // a second problem, a line of the file, or another file
            let bad = "/d/desk.conf:4: BAD is not a key vtium reads".to_owned();
            assert!(!only_no_route(&[&line, &bad], "/d/desk.conf"), "{line}");
            let numbered = format!("/d/desk.conf:4: {missing}");
            assert!(!only_no_route(&[&numbered], "/d/desk.conf"), "{line}");
            assert!(!only_no_route(&[&line], "/d/other.conf"), "{line}");
        }
        assert!(!only_no_route::<&str>(&[], "/d/desk.conf"));
        assert!(!says_no_route("No display rule sends a display to a head."));
        assert!(!says_no_route("Head is isolated"));
        assert!(!says_no_route("BAD is not a key vtium reads"));
    }

    // a running vtium reads the batch file, vtium.conf and the font sets
    // again when it reloads, so an install of any of them reloads vtium
    #[test]
    fn an_install_of_the_batch_vtium_conf_or_a_font_set_reloads_vtium() {
        let edit = |path: &str| FileEdit {
            path: PathBuf::from(path),
            old: None,
            new: String::new(),
        };
        let ready = |files: Vec<FileEdit>, conf: bool| Ready {
            changes: Default::default(),
            plan: Plan {
                files,
                removals: Vec::new(),
                system_fonts: Vec::new(),
                accepts: Accepts::Nothing,
                after: After::Caller,
                reviewed: None,
                away: false,
            },
            replaced: None,
            conf,
        };
        let batch = ready(vec![edit("/etc/vtium/batch.conf")], false);
        assert!(batch.plan.writes_batch());
        assert!(batch.reloads());
        let frit = ready(vec![edit("/etc/vtium/fonts/mono.vtfrit")], false);
        assert_eq!(frit.plan.font_sets(), 1);
        assert!(frit.reloads());
        let conf = ready(
            vec![edit("/etc/vtium/batch.conf"), edit("/etc/vtium/vtium.conf")],
            true,
        );
        assert!(conf.reloads());
    }

    #[test]
    fn the_state_says_lines_added_and_removed() {
        assert_eq!(
            State::Changed {
                added: 3,
                removed: 1
            }
            .words(),
            "3 lines added, 1 removed"
        );
        assert_eq!(
            State::Changed {
                added: 1,
                removed: 0
            }
            .words(),
            "1 line added"
        );
        assert_eq!(
            State::Changed {
                added: 0,
                removed: 2
            }
            .words(),
            "2 lines removed"
        );
        assert_eq!(counts("a\nb\n", "a\nB\nc\n"), (2, 1));
    }

    // As root, the save runs `apply DIR` as a child through the runner,
    // as a user's save runs it through sudo, with no sudo and no option,
    // its draft in a folder of root's own that is gone once it ran; so the
    // process that saves never waits on the trial in its own thread, nor
    // has the signals it holds taken.
    //
    // References:
    // - ADR-1201 D5: `apply DIR` as the privileged step, which takes no option as root.
    // - ADR-1401 D12, its note of 2026-12-03: `apply` waits until vtium shows the trial.
    #[test]
    #[expect(
        clippy::unwrap_used,
        clippy::panic,
        reason = "a test fails by panicking"
    )]
    fn root_s_save_runs_apply_as_a_child_of_its_own() {
        let dir = crate::scratch::Scratch::new("drafts-root-put");
        let etc = dir.join("etc");
        std::fs::create_dir_all(&etc).unwrap();
        let paths = crate::places::Paths {
            configdir: etc.clone(),
            frits: Err("no frits".to_owned()),
            drafts: dir.join("bundles"),
            sudo: "sudo".into(),
            vtium: "vtium".into(),
            helper: crate::specimen::Helper::at(dir.join("no-helper")),
            sys: dir.join("sys"),
        };
        let session = Session {
            store: crate::store::Store {
                config: dir.join("config"),
                state: dir.join("state"),
            },
            paths: &paths,
        };
        let plan = Plan {
            files: vec![FileEdit {
                path: etc.join("vtium.conf"),
                old: None,
                new: "font-size=13\n".to_owned(),
            }],
            ..Plan::default()
        };
        let mut ran = Vec::new();
        let mut run = |argv: &[OsString]| {
            let draft = PathBuf::from(argv.get(2).unwrap());
            assert!(draft.join(crate::apply::MANIFEST).is_file(), "{argv:?}");
            ran.push(argv.to_vec());
            Ok((true, "wrote\t/etc/vtium/vtium.conf\n".to_owned()))
        };
        let mut out = Vec::new();
        session.put_as(true, &plan, &mut run, &mut out).unwrap();
        let [argv] = ran.as_slice() else {
            panic!("{ran:?}");
        };
        assert_eq!(argv.get(1).map(OsString::as_os_str), Some("apply".as_ref()));
        assert_eq!(argv.len(), 3, "{argv:?}");
        assert!(!PathBuf::from(argv.get(2).unwrap()).exists(), "{argv:?}");
        assert_eq!(
            String::from_utf8_lossy(&out),
            "wrote\t/etc/vtium/vtium.conf\n"
        );
    }

    #[test]
    fn sudo_s_refusal_is_exit_4_and_apply_s_is_the_check_s() {
        assert_eq!(
            classify("sudo: 3 incorrect password attempts\n", true).code(),
            4
        );
        assert_eq!(classify("vtium-config: vtium.conf line 3: vtium check-config refused this line\nNothing was installed.\n", true).code(), 1);
        assert_eq!(
            classify(
                &format!(
                    "vtium-config: /etc/vtium/vtium.conf {}\n",
                    crate::apply::words::CHANGED
                ),
                false
            )
            .code(),
            3
        );
        assert_eq!(
            classify("failed /etc/vtium/vtium.conf: No space left\n", true).code(),
            5
        );
        // a trial that went back says so, as Save's last screen does
        let went_back = classify(
            "trial wait 3\ntrial shown 3\ntrial reverted 3\nvtium-config: The vtium on VT 3 went back.\nNothing was installed.\n",
            true,
        );
        assert_eq!(went_back.code(), 1);
        assert_eq!(went_back.text(), crate::words::trial_went_back(3));
        // a trial vtium refused says vtium's answer, not that it went back
        let refused = classify(
            "trial wait 3\ntrial refused 3 error no-supervisor\nvtium-config: The vtium on VT 3 did not try it.\nNothing was installed.\n",
            true,
        );
        assert_eq!(refused.code(), 1);
        let answer = vtium_settings::control::Answer::NoSupervisor;
        assert_eq!(
            refused.text(),
            crate::words::trial_refused(&crate::words::trial_said(3, &answer))
        );
    }

    #[test]
    fn a_diff_names_each_changed_line() {
        assert_eq!(
            diff("a", "x\ny\n", "b", "x\nz\n"),
            "--- a\n+++ b\n@@ line 2\n-y\n+z\n"
        );
    }
}
