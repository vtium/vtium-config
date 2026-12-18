//! Whether the live trial of a route can run as the open document
//! configures it, or waits for Save.
//!
//! The live trial stages only vtium.conf and the batch file for the
//! console, and installs nothing under /etc. The console draws only the
//! font sets and the color schemes that Save installed, and only the fonts
//! that the installed batch makes active. So a draft that adds or changes
//! a font set or a color scheme, or that uses a font that only its own
//! changes activate, waits for Save: `p` and `route use` say so and offer
//! Save first, as Use does for a look ([`crate::using::guard`]), and ask
//! root for nothing.
//!
//! References:
//! - The UI spec's rules on every screen, rule 4 (docs/design-notes/vtium-config/ui-spec/every-screen.md): the Flow tab's live trial of a route is a Use, and Use draws only active resources and offers Save first for what only the changes not saved hold.
//! - ADR-1205 D4: the console tries only fonts the batch makes active.
//! - The UI spec's rules on every screen, rule 9: the TUI and the command run the same code and say the same words.

use crate::fontuse::State;
use crate::ui::{Message, Shared};

use super::words;

/// Why the live trial of a route waits for Save, as the message line
/// offers Save first, or `None` where the console can try the open
/// document as it stands.
pub fn save_first(shared: &Shared) -> Option<Message> {
    let document = shared.document();
    let content = document.content();
    let installed = document.installed();
    // a font set or a color scheme the draft adds or changes: the console
    // draws the installed one, or none, until Save installs the draft's
    let drafted =
        |text: &String, there: Option<&Vec<u8>>| there.map(Vec::as_slice) != Some(text.as_bytes());
    if let Some((name, _)) = content
        .font_sets
        .kept
        .iter()
        .find(|(name, text)| drafted(text, installed.frits.get(*name)))
    {
        return Some(words::trial_after_save_font_set(name));
    }
    if let Some((name, _)) = content
        .schemes
        .kept
        .iter()
        .find(|(name, text)| drafted(text, installed.schemes.get(*name)))
    {
        return Some(words::trial_after_save_scheme(name));
    }
    // active only through the draft: the installed batch does not list the
    // file the activation acts on, a font of the person's own by the
    // system copy that stands for it
    let mut activated: Vec<&std::path::Path> = shared
        .fonts
        .used()
        .fonts
        .iter()
        .filter(|f| f.state == State::Active)
        .filter_map(|f| f.copy.as_deref().or(f.path.as_deref()))
        .filter(|p| !shared.fonts.held_for_trial(p, &content.active))
        .collect();
    activated.sort();
    activated.dedup();
    (!activated.is_empty()).then(|| words::trial_save_first(activated.len()))
}
