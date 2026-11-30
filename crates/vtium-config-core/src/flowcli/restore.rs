//! `history` and `restore`: the vtium.conf files that installs replaced,
//! and putting one back. `restore N` copies file N into the current draft;
//! `restore N --apply` then installs the draft as `install` does, through
//! the same check and the same root step, and says first when each part
//! takes effect, in the words Save's review uses.
//!
//! References:
//! - ADR-1403 D8: `history` and `restore`, and the install they share
//!   with `install`.
//! - ADR-1201 D5: vtium reads vtium.conf when it starts on a VT, and the
//!   step after an install of the system's file.

use super::{Args, Command, at_terminal, number, words};
use crate::drafts::Verdict;
use crate::effect::{Offer, Parts};
use crate::outcome::Fail;

impl Command<'_, '_> {
    /// `history`: the installed history, newest first, or the line that
    /// says no install has replaced a vtium.conf yet.
    pub(super) fn history(&mut self, words: &[String]) -> Result<(), Fail> {
        if !words.is_empty() {
            return Err(Fail::Usage(words::HISTORY_TAKES.to_owned()));
        }
        let history = self.session.store.history()?;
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
    pub(super) fn restore(&mut self, words: &[String]) -> Result<(), Fail> {
        let args = Args::parse(words, &["--dry-run", "--apply"], &[])?;
        let n = match args.words.as_slice() {
            [] => 1,
            [n] => number(n)?,
            _ => return Err(Fail::Usage(words::RESTORE_TAKES.to_owned())),
        };
        let history = self.session.store.history()?;
        let file = n
            .checked_sub(1)
            .and_then(|i| history.get(i))
            .ok_or_else(|| Fail::Usage(words::no_earlier_file(n)))?;
        let restored = crate::places::read_conf(&file.path)
            .map_err(Fail::File)?
            .unwrap_or_default();
        let (name, text) = self.session.current()?;
        match (args.has("--apply"), args.has("--dry-run")) {
            (false, dry_run) => self.write(&name, &text, &restored, dry_run, false),
            (true, true) => self.apply_dry_run(&name, &restored),
            (true, false) => {
                // the draft is written whatever the check says, as every
                // change is; the install then checks it, and refuses what
                // `install` refuses
                self.write(&name, &text, &restored, false, false)?;
                self.takes_effect(&name, &restored)?;
                self.install_draft(&name, &restored, false)
            }
        }
    }

    /// `restore N --apply --dry-run`: what the install would change in the
    /// installed vtium.conf, what the check finds in `restored`, and when
    /// each part would take effect; it writes nothing and installs nothing.
    fn apply_dry_run(&mut self, name: &str, restored: &str) -> Result<(), Fail> {
        let installed = self.session.installed()?.unwrap_or_default();
        let target = self.session.installed_path();
        let shown = target.to_string_lossy();
        let _ = write!(
            self.out,
            "{}",
            crate::drafts::diff(&shown, &installed, &format!("{shown} (after)"), restored)
        );
        let path = self.session.store.draft_path(name)?;
        let checked = self.session.check(name, restored, &path)?;
        self.print_check(&checked);
        self.takes_effect(name, restored)?;
        self.say(if checked.verdict == Verdict::Passed {
            words::APPLY_DRY_RUN_PASSES
        } else {
            words::APPLY_DRY_RUN_PROBLEMS
        });
        Ok(())
    }

    /// Says when each part of installing the draft `name`, with `text` as
    /// its vtium.conf, takes effect, in the words of Save's review, with
    /// the start and restart offered as `install` offers them here.
    fn takes_effect(&mut self, name: &str, text: &str) -> Result<(), Fail> {
        let offer = if at_terminal() {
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
