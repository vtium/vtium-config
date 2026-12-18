//! A pick of a font in the TUI: the [`Picker`] built from the shared
//! state, so a tab picks a font through the same code as `look set
//! --font`, and the look that the console draws, which a pick gives the
//! font unless the person picks another look.
//!
//! The picker reads the open document, what the loop read of the machine
//! for the font states, and the fonts found. Each file stands for the
//! family the font helper described, so building the picker reads no
//! file. The command line reads each file's name table too, because it
//! resolves a name the person typed.
//!
//! When the TUI reads a draft whose `font-name` names an installed font
//! and no font set, as one written by hand does, it makes the same pick
//! of that font, as `set font-name` does ([`named_font`]).
//!
//! References:
//! - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 9: every action has a command, and both run the same code.
//! - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md, "The screens": a font's card offers `[u] Use in a look`, which sets the font of the console's look unless the person picks another look.

use std::collections::BTreeSet;
use std::path::PathBuf;

use crate::document::Made;
use crate::fontuse::table::with_machine;
use crate::ui::Shared;

use super::{Picker, names};

/// Runs `f` with the picker of the shared state `shared`: its open
/// document, the font sets' directory, the machine as the loop last read
/// it, and the fonts found. `None` until the loop has read the machine,
/// since a pick judged against nothing would activate every font it
/// names.
pub fn with_picker<R>(shared: &Shared, f: impl FnOnce(&Picker<'_>) -> R) -> Option<R> {
    let reads = shared.fonts.reads()?;
    let fonts = &shared.found.fonts;
    let files = names::named_files(fonts, &|_| Vec::new());
    let console = crate::using::console_head(shared);
    Some(with_machine(
        reads,
        fonts,
        shared.fonts.copies(),
        |machine| {
            f(&Picker {
                document: shared.document(),
                frits: reads.frits.as_deref(),
                machine,
                files: &files,
                console: console.as_deref(),
            })
        },
    ))
}

/// A `font-name` of a document: the look it is for, `None` for the top
/// level's, and its value.
pub type FontName = (Option<String>, String);

/// The first `font-name` of the open document that names no font set
/// and that `tried` does not hold, by its look, `None` for the top level,
/// and its value, with the pick of the installed font it names, or why
/// there is none ([`Picker::pick_named`]). `None` where no such value
/// names an installed font, or until the loop has read the machine.
pub fn named_font(
    shared: &Shared,
    tried: &BTreeSet<FontName>,
) -> Option<(FontName, Result<Made, String>)> {
    with_picker(shared, |picker| {
        // A missing name stays missing for every look in this scan.
        // A pick or a refusal ends the scan, so neither is skipped.
        let mut seen = BTreeSet::new();
        for named @ (look, value) in &picker.unpicked() {
            if !tried.contains(named)
                && seen.insert(value)
                && let Some(made) = picker.pick_named(look.as_deref(), value)
            {
                return Some((named.clone(), made));
            }
        }
        None
    })?
}

/// The folder a font of the person's own goes to when it is installed for
/// everyone, as the loop last read it; `None` until it has.
pub fn system_fonts(shared: &Shared) -> Option<PathBuf> {
    shared.fonts.reads()?.system_fonts.clone()
}

/// The look that the console's display group draws in the open document,
/// its `look =`; `None` where the document does not say which display
/// group is the console's.
pub fn console_look(shared: &Shared) -> Option<String> {
    let head = crate::using::console_head(shared)?;
    crate::ops::heads_run(shared.document().text())
        .into_iter()
        .find(|h| h.name == head)
        .map(|h| h.look)
}

/// The looks of the open document that a pick can give a font, by name,
/// with the console's look first where the document names it, then the
/// rest in the file's order.
pub fn looks(shared: &Shared) -> Vec<String> {
    let mut out: Vec<String> = crate::look::looks(shared.document().text())
        .into_iter()
        .map(|l| l.name)
        .collect();
    if let Some(console) = console_look(shared) {
        out.retain(|l| *l != console);
        out.insert(0, console);
    }
    out
}
