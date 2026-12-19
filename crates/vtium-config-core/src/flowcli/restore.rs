//! `history` and `restore`: the vtium.conf files that installs replaced,
//! and putting one back. `restore N` copies file N into the current draft;
//! `restore N --apply` then installs the draft as `install` does, through
//! the same check and the same root step, and says first when each part
//! takes effect, in the words Save's review uses. It is the way back from
//! a hand edit of the installed file, so it installs over a change made
//! on disk, as `install --overwrite` does, and the history keeps the file
//! it replaces. `restore --default`
//! installs vtium's default configuration the same way, after a yes, from
//! a new draft of its own, so the install is one more file in the history
//! and `restore N --apply` brings back the file it replaced.
//!
//! References:
//! - ADR-1403 D8: `history` and `restore`, and the install they share
//!   with `install`.
//! - ADR-1201 D5: the step after an install of the system's file.
//! - ADR-1406 D9: restore takes the same step as Save, so each running
//!   vtium reloads the restored file and the sessions keep running.

use super::{Args, Command, number, words};
use crate::drafts::{From, Over, Verdict};
use crate::effect::{Offer, Parts};
use crate::outcome::Fail;

impl Command<'_, '_> {
    /// `history`: the installed history, newest first, or the line that
    /// says no install has replaced a vtium.conf yet.
    pub(super) fn history(&mut self, words: &[String]) -> Result<(), Fail> {
        if !words.is_empty() {
            return Err(Fail::Usage(words::HISTORY_TAKES.to_owned()));
        }
        let history = self
            .session
            .store
            .history_of(&self.session.installed_path())?;
        if history.is_empty() {
            self.say(crate::words::NO_HISTORY);
        }
        for (i, h) in history.iter().enumerate() {
            let when = crate::report::utc_text(h.when);
            self.say(&format!(
                "{}\t{}\t{when}",
                i.saturating_add(1),
                h.file_name()
            ));
        }
        Ok(())
    }

    /// `restore [N] [--apply] [--dry-run]`: history file N, the newest
    /// when none is given, into the current draft, in place of the draft's
    /// vtium.conf; the font set, color scheme and activation changes that
    /// wait beside the draft stay. With `--apply` it then installs the
    /// draft, those changes with it, as `install` does.
    /// `restore --default` installs vtium's default configuration instead
    /// ([`Command::restore_default`]).
    pub(super) fn restore(&mut self, words: &[String]) -> Result<(), Fail> {
        let args = Args::parse(words, &["--dry-run", "--apply", "--default", "--yes"], &[])?;
        if args.has("--default") {
            if !args.words.is_empty() || args.has("--apply") {
                return Err(Fail::Usage(words::RESTORE_DEFAULT_TAKES.to_owned()));
            }
            return self.restore_default(args.has("--yes"), args.has("--dry-run"));
        }
        if args.has("--yes") {
            return Err(Fail::Usage(words::YES_GOES_WITH_DEFAULT.to_owned()));
        }
        let n = match args.words.as_slice() {
            [] => 1,
            [n] => number(n)?,
            _ => return Err(Fail::Usage(words::RESTORE_TAKES.to_owned())),
        };
        let history = self
            .session
            .store
            .history_of(&self.session.installed_path())?;
        let file = n
            .checked_sub(1)
            .and_then(|i| history.get(i))
            .ok_or_else(|| Fail::Usage(words::no_earlier_file(n)))?;
        let restored = crate::places::read_conf(&file.path)
            .map_err(Fail::File)?
            .unwrap_or_default();
        let (name, text) = self.session.current()?;
        match (args.has("--apply"), args.has("--dry-run")) {
            (false, true) => self.write(&name, &text, &restored, true, false),
            // Use this snapshot's change, so the step has the TUI's name
            (false, false) => {
                let version = crate::document::Version {
                    draft: file.draft.clone(),
                    number: file.number,
                    when: file.when,
                    text: restored,
                };
                let wrote = words::wrote(self.session.store.draft_path(&name)?.display());
                let document = crate::document::OnDisk::open(self.session)?;
                self.change_on(&args, document, None, |_, _| {
                    Ok(Some(crate::document::Made {
                        change: crate::versions::history::use_version(&version),
                        said: wrote,
                    }))
                })
            }
            (true, true) => self.apply_dry_run(&name, &restored, DryRun::Restore),
            (true, false) => {
                // the draft is written whatever the check says, as every
                // change is; the install then checks it, and refuses what
                // `install` refuses, but a change made on disk to the
                // installed file: restore is the way back from a hand edit,
                // so it installs over it, and the history keeps it
                self.write(&name, &text, &restored, false, false)?;
                self.takes_effect(&name, &restored)?;
                self.install_draft(&name, &restored, false, Over::Overwrite)
            }
        }
    }

    /// `restore --default [--yes] [--dry-run]`: vtium's default
    /// configuration, [`crate::drafts::default_text`], installed as
    /// `restore N --apply` installs a file, from a new draft named
    /// `default` (or `default-2` and on, when that name is taken). The
    /// draft that was current stays as it was, with the changes that wait
    /// beside it, and the new draft has none, so the install writes only
    /// the default vtium.conf. Before it installs, it shows the change to
    /// the installed vtium.conf, says that the history keeps the file it
    /// replaces, and when each part takes effect, then asks for a yes at
    /// a terminal: the gate. `yes` answers the gate, and with no terminal
    /// and no `yes` it refuses before it says anything else, exit 1. With
    /// `dry_run` it shows the same and makes no draft and installs nothing.
    fn restore_default(&mut self, yes: bool, dry_run: bool) -> Result<(), Fail> {
        let terminal = crate::vts::at_terminal();
        if !dry_run && !yes && !terminal {
            return Err(Fail::Check(words::DEFAULT_NEEDS_YES.to_owned()));
        }
        let text = crate::drafts::default_text();
        let installed = self.session.installed()?;
        let target = self.session.installed_path();
        if installed.as_deref() == Some(text.as_str()) {
            self.say(&words::already_default(target.display()));
            return Ok(());
        }
        let name = self.session.store.free_name(words::DEFAULT_DRAFT)?;
        if dry_run {
            return self.apply_dry_run(&name, &text, DryRun::Default);
        }
        self.show_install(&text)?;
        self.say(&match installed {
            Some(_) => words::default_replaces(target.display()),
            None => words::default_replaces_nothing(target.display()),
        });
        self.takes_effect(&name, &text)?;
        if !yes && !crate::vts::ask_line(self.out, words::DEFAULT_QUESTION) {
            return Err(Fail::Check(words::DEFAULT_NOT_INSTALLED.to_owned()));
        }
        let made = self.session.make(&name, From::Empty)?;
        self.say(&words::wrote(
            self.session.store.draft_path(&name)?.display(),
        ));
        self.say(&words::now_current(&name));
        self.install_draft(&name, &made, false, Over::Refuse)
    }

    /// Shows what installing `text` would change in the installed
    /// vtium.conf, as a difference.
    fn show_install(&mut self, text: &str) -> Result<(), Fail> {
        let installed = self.session.installed()?.unwrap_or_default();
        let target = self.session.installed_path();
        let shown = target.to_string_lossy();
        let _ = write!(
            self.out,
            "{}",
            crate::drafts::diff(&shown, &installed, &words::after(&shown), text)
        );
        Ok(())
    }

    /// `restore N --apply --dry-run` and `restore --default --dry-run`:
    /// what the install would change in the installed vtium.conf, what the
    /// check finds in `restored`, and when each part would take effect; it
    /// writes nothing and installs nothing, and its last line says so in
    /// the words of `kind`.
    fn apply_dry_run(&mut self, name: &str, restored: &str, kind: DryRun) -> Result<(), Fail> {
        self.show_install(restored)?;
        let path = self.session.store.draft_path(name)?;
        let checked = self.session.check(name, restored, &path)?;
        self.print_check(&checked);
        self.takes_effect(name, restored)?;
        let passed = checked.verdict == Verdict::Passed;
        self.say(match (kind, passed) {
            (DryRun::Restore, true) => words::APPLY_DRY_RUN_PASSES,
            (DryRun::Restore, false) => words::APPLY_DRY_RUN_PROBLEMS,
            (DryRun::Default, true) => words::DEFAULT_DRY_RUN_PASSES,
            (DryRun::Default, false) => words::DEFAULT_DRY_RUN_PROBLEMS,
        });
        Ok(())
    }

    /// Says when each part of installing the draft `name`, with `text` as
    /// its vtium.conf, takes effect, in the words of Save's review, with
    /// the start and restart offered as `install` offers them here.
    fn takes_effect(&mut self, name: &str, text: &str) -> Result<(), Fail> {
        let offer = if crate::vts::at_terminal() {
            Offer::AfterInstalling
        } else {
            Offer::PrintsCommands
        };
        let parts = Parts::of(self.session, name, text, offer)?;
        for line in crate::effect::words::takes_effect(parts) {
            self.say(&line);
        }
        Ok(())
    }
}

/// Which restore a dry run stands for: `restore N --apply`, which would
/// copy a file into the current draft, or `restore --default`, which
/// would make a draft of its own.
#[derive(Clone, Copy)]
enum DryRun {
    Restore,
    Default,
}
