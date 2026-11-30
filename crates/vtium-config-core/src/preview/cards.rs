//! The script cards of the Fonts tab's sample region: which scripts of a
//! font get a card, with the sentences each shows, and where a card's
//! picture goes.
//!
//! The sample characters card shows a font's everyday characters. A font
//! that covers more scripts than Latin, Greek and Cyrillic gets a card for
//! each of the others that vtium-script-samples has sentences for, in the
//! order the font helper's description lists the scripts. Each card shows
//! its script's sentences drawn in the font, one after another as running
//! text, as many whole sentences as its rows hold ([`running`],
//! [`crate::specimen::lay_out_card`]). A sentence that does not fit whole
//! in the rows left is left out rather than cut, and a later, shorter one
//! that fits still shows.
//!
//! References:
//! - ADR-1201 D4, its note of 2026-11-29: the script cards, their order, and their sentences.

use vtium_script_samples::{Sample, Sentence};

use super::Place;

/// The scripts the sample characters card already shows, which get no
/// card of their own.
pub const EVERYDAY: [&str; 3] = ["Latin", "Greek", "Cyrillic"];

/// A script card a tab shows: its script, the sentences it draws, and the
/// place inside the card's border where its picture goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Card {
    pub script: &'static str,
    pub sentences: &'static [Sentence],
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

/// The running text of `sentences` that a card holds: each sentence in
/// order after the last, a space between them, as long as `fits` says the
/// text so far still fits the card. A sentence after which the text no
/// longer fits is left out whole, and the next is tried, so a card never
/// shows part of a sentence. Empty where no sentence fits.
pub fn running(sentences: &[Sentence], fits: impl Fn(&str) -> bool) -> String {
    let mut text = String::new();
    for sentence in sentences {
        let before = text.len();
        if !text.is_empty() {
            text.push(' ');
        }
        text.push_str(sentence.text);
        if !fits(&text) {
            text.truncate(before);
        }
    }
    text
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

    const fn sentence(text: &'static str) -> Sentence {
        Sentence {
            text,
            english: "",
            source: vtium_script_samples::Source::Provisional,
        }
    }

    // the sentences follow one another while they fit, and one that does
    // not fit whole is left out while a later one that fits still shows
    #[test]
    fn the_running_text_holds_the_whole_sentences_that_fit() {
        let sentences = [
            sentence("One two."),
            sentence("Three four five."),
            sentence("Six seven eight nine ten."),
            sentence("Eleven."),
        ];
        let at_most = |n: usize| move |t: &str| t.chars().count() <= n;
        assert_eq!(
            running(&sentences, at_most(100)),
            "One two. Three four five. Six seven eight nine ten. Eleven."
        );
        assert_eq!(
            running(&sentences, at_most(33)),
            "One two. Three four five. Eleven."
        );
        assert_eq!(running(&sentences, at_most(8)), "One two.");
        assert_eq!(running(&sentences, at_most(7)), "Eleven.");
        assert_eq!(running(&sentences, at_most(3)), "");
    }
}
