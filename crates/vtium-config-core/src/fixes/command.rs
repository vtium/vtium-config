//! `check --fix`: the TUI's `[f] Fix` on the command line, for each
//! problem of the current draft that has a fix vtium-config makes itself.
//! A fix that only goes to the place of its problem acts on the TUI's
//! screen, so on the command line its problem is listed as `check` lists
//! it. Today the fixes that make the change are those of fonts that the
//! configuration uses and that are not active ([`super::Row::automatic`]).
//! Both play Activate needed fonts, and `check --fix` runs it through the
//! same [`crate::fontuse::activate::activate`], on the same document, so
//! the change is one step that `undo` takes back, and it says what the
//! TUI's message line says. Then it lists each problem the check finds
//! that the change has not answered, and exits 1 while any is left.
//!
//! References:
//! - The UI spec's rules on every screen, rule 9 (docs/design-notes/vtium-config/ui-spec/every-screen.md): Fix a problem gains `vtium-config check --fix`, which runs the code the TUI runs and says the same words.
//! - ADR-1403 D11, "Problems and their fixes": the fixes that make the change and those that only go to the place.
//! - ADR-1205 D4, "Fonts a configuration uses but has not activated": Activate needed fonts as one change.

use std::io::Write;

use crate::batch::needed::Needed;
use crate::document::{Documents, OnDisk};
use crate::drafts::{Checked, Session};
use crate::fontuse::activate::{Scope, activate};
use crate::outcome::Fail;
use crate::places::Paths;
use crate::store::Store;

/// Runs `check --fix` on the current draft under `paths`, writing to `out`
/// and `err`; returns the exit status: 0 when no problem is left, 1 when
/// one is, and a failure's own status when the command cannot run.
pub fn run(paths: &Paths, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let ran = Store::system().and_then(|store| fix(&Session { store, paths }, out));
    match ran {
        Ok(left) => u8::from(left),
        Err(fail) => {
            let _ = writeln!(err, "{}", crate::words::program_error(fail.text()));
            fail.code()
        }
    }
}

/// Fixes what the TUI's `[f]` fixes in the current draft of `session`,
/// prints what it did and each problem left, and says whether any is
/// left.
fn fix(session: &Session<'_>, out: &mut dyn Write) -> Result<bool, Fail> {
    let needed = Needed::find(session)?;
    let document = OnDisk::open(session)?;
    let desk = OnDisk::new(session.store.clone(), session.installed_path());
    let mut documents = Documents::new(document, Box::new(desk));
    if !needed.done.activated.is_empty() {
        let done = activate(&mut documents, &needed.used, Scope::All).map_err(Fail::Check)?;
        let _ = writeln!(out, "{}", done.message().line);
    }
    let document = documents.document();
    let (name, text) = (document.name(), document.text());
    let checked = session.check(name, text, &session.store.draft_path(name)?)?;
    // the console's check reads the fonts active now, so until the install
    // it still names each font the draft now activates
    let used = needed.walk(document);
    let open = |lines: Vec<String>| -> Vec<String> {
        lines
            .into_iter()
            .filter(|line| !crate::fontuse::checked::answered(&used, line))
            .collect()
    };
    let checked = Checked {
        verdict: checked.verdict,
        problems: open(checked.problems),
        notes: open(checked.notes),
    };
    for line in session.report(name, text, &checked)? {
        let _ = writeln!(out, "{line}");
    }
    Ok(!checked.problems.is_empty())
}
