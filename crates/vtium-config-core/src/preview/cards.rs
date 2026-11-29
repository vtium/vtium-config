//! The script cards of the Fonts tab's sample region: which scripts of a
//! font get a card, with the sentence each shows, and where a card's
//! picture goes.
//!
//! The sample characters card shows a font's everyday characters. A font
//! that covers more scripts than Latin, Greek and Cyrillic gets a card for
//! each of the others that vtium-script-samples has a sentence for, in the
//! order the font helper's description lists the scripts. Each card shows
//! its sentence drawn in the font ([`crate::specimen::lay_out_text`]).
//!
//! References:
//! - ADR-1201 D4, its note of 2026-11-29: the script cards, their order, and their sentences.

use vtium_script_samples::Sample;

use super::Place;

/// The scripts the sample characters card already shows, which get no
/// card of their own.
pub const EVERYDAY: [&str; 3] = ["Latin", "Greek", "Cyrillic"];

/// A script card a tab shows: its script, the sentence it draws, and the
/// place inside the card's border where its picture goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Card {
    pub script: &'static str,
    pub text: &'static str,
    pub place: Place,
}

/// The sentences of the scripts in `scripts`, a face's scripts in its
/// description's order, that get a card: each beyond [`EVERYDAY`] that
/// vtium-script-samples has a sentence for.
pub fn samples(scripts: &[&str]) -> Vec<&'static Sample> {
    scripts
        .iter()
        .filter(|s| !EVERYDAY.contains(s))
        .filter_map(|s| vtium_script_samples::of(s))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // every script the font helper can name beyond the everyday three has
    // a sentence, so no font that covers one goes without its card
    #[test]
    fn every_script_the_font_helper_names_has_a_sentence() {
        for script in vtium_font_helper::describe::SCRIPTS.iter().map(|s| s.name) {
            if EVERYDAY.contains(&script) {
                continue;
            }
            assert!(vtium_script_samples::of(script).is_some(), "{script}");
        }
    }

    #[test]
    fn the_everyday_scripts_get_no_card() {
        assert!(samples(&["Latin", "Greek", "Cyrillic"]).is_empty());
        let got: Vec<&str> = samples(&["Latin", "Ethiopic", "Han"])
            .iter()
            .map(|s| s.script)
            .collect();
        assert_eq!(got, ["Ethiopic", "Han"]);
    }
}
