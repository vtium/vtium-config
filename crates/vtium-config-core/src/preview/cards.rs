//! The script cards of the Fonts tab's sample region: which scripts of a
//! font get a card, with the sentences each shows, and where a card's
//! picture goes.
//!
//! The sample characters card shows a font's everyday characters, in
//! Latin, the person's own script. A font that covers Latin shows that
//! card alone, whatever else it covers, because many Latin fonts carry a
//! few letters of Hebrew or Ethiopic, and a card for each tells the
//! person nothing they choose a font by. A font that covers only other scripts
//! gets a card for each of them beyond Latin, Greek and Cyrillic that
//! vtium-script-samples has sentences for, in the order the font helper's
//! description lists the scripts. The font's own facts still list every
//! script it covers. Each card shows
//! its script's sentences drawn in the font, one after another as running
//! text, as many whole sentences as its rows hold ([`running`],
//! [`crate::specimen::lay_out_card`]). A sentence that does not fit whole
//! in the rows left is left out rather than cut, and a later, shorter one
//! that fits still shows. The Braille card fills the rows its sentence
//! leaves with patterns drawn in braille cells ([`card_lines`]). Its
//! picture takes each braille cell from where the open document has the
//! console take Braille ([`crate::specimen::braille_source`]).
//!
//! References:
//! - ADR-1201 D4, its note of 2026-11-29: the script cards, their order, and their sentences.
//! - vtium-settings' key table, `glyph-source-braille`: where the console takes Braille from.
//! - The UI spec's rules on every screen, rule 20 (docs/design-notes/vtium-config/ui-spec/every-screen.md): a screen shows what the person needs to decide, so a font of the person's own script shows that script alone.

use vtium_script_samples::{After, Sample, Sentence};

use super::Place;
use crate::found::fonts::Filter;

/// The content of the preview. Both orders of a nested font group name
/// the same writing system and property. The look draws the test card
/// through the same font set, palette and effect as its shell sample.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Article {
    #[default]
    Standard,
    Matched {
        writing: Option<Filter>,
        feature: Option<Filter>,
    },
    Test,
}

/// The scripts the sample characters card already shows, which get no
/// card of their own.
pub const EVERYDAY: [&str; 3] = ["Latin", "Greek", "Cyrillic"];

/// A script card a tab shows: its script, the sentences it draws, what
/// fills its rows after them, and the place inside the card's border where
/// its picture goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Card {
    pub script: &'static str,
    pub sentences: &'static [Sentence],
    pub after: After,
    pub place: Place,
}

/// The script the sample characters card shows, the person's own, which
/// a font that covers it shows alone.
const OWN: &str = "Latin";

/// The sentences of the scripts in `scripts`, a face's scripts in its
/// description's order, that get a card: none where the face covers
/// Latin, the person's own script, and otherwise each beyond [`EVERYDAY`] that
/// vtium-script-samples has a sentence for.
pub fn samples(scripts: &[&str]) -> Vec<&'static Sample> {
    if scripts.contains(&OWN) {
        return Vec::new();
    }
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

/// The lines of a card of `cols` columns and `rows` rows: the running
/// text of `sentences` ([`running`]) in the lines `wrap` breaks it into,
/// then `after`'s lines in every row the sentences leave.
pub fn card_lines(
    sentences: &[Sentence],
    after: After,
    (cols, rows): (usize, usize),
    wrap: impl Fn(&str) -> Vec<String>,
) -> Vec<String> {
    let text = running(sentences, |t| wrap(t).len() <= rows);
    let mut lines = wrap(&text);
    lines.truncate(rows);
    let left = rows.saturating_sub(lines.len());
    lines.extend(after.lines(cols, left));
    lines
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
        let got: Vec<&str> = samples(&["Cyrillic", "Ethiopic", "Han"])
            .iter()
            .map(|s| s.script)
            .collect();
        assert_eq!(got, ["Ethiopic", "Han"]);
    }

    // a font of the person's own script shows it alone, whatever else it
    // covers
    #[test]
    fn a_font_that_covers_latin_gets_no_card() {
        assert!(samples(&["Latin", "Hebrew", "Ethiopic", "Han"]).is_empty());
        assert!(samples(&["Hebrew", "Latin"]).is_empty());
        let got: Vec<&str> = samples(&["Hebrew"]).iter().map(|s| s.script).collect();
        assert_eq!(got, ["Hebrew"]);
    }

    const fn sentence(text: &'static str) -> Sentence {
        Sentence {
            text,
            english: "",
            source: vtium_script_samples::Source::Vtium,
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

    /// `text` in lines of one word each.
    fn by_word(text: &str) -> Vec<String> {
        text.split(' ')
            .filter(|w| !w.is_empty())
            .map(str::to_owned)
            .collect()
    }

    // the Braille card's patterns fill exactly the rows its sentence
    // leaves, at the card's width, and a card of any other script shows
    // its sentences alone
    #[test]
    fn the_patterns_fill_the_rows_the_sentence_leaves() {
        let sentences = [sentence("One two."), sentence("Three.")];
        let lines = card_lines(&sentences, After::BraillePatterns, (6, 5), by_word);
        let mut want = by_word("One two. Three.");
        want.extend(vtium_script_samples::patterns::patterns(6, 2));
        assert_eq!(lines, want);
        assert_eq!(lines.len(), 5);
        let lines = card_lines(&sentences, After::Nothing, (6, 5), by_word);
        assert_eq!(lines, ["One", "two.", "Three."]);
        // a sentence that fills the card leaves no row to the patterns
        let lines = card_lines(&sentences, After::BraillePatterns, (6, 3), by_word);
        assert_eq!(lines, ["One", "two.", "Three."]);
    }
}
