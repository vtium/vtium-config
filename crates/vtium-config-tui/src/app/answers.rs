//! The font helper's answers, as the App takes them, and the preview of
//! the open tab that each answer and each event moves on.
//!
//! After each event the App asks the open tab what it previews and where
//! ([`vtium_config_widgets::tab::Tab::preview`]), and hands that to the
//! pictures, which ask the loop for the next step of the font helper. Each
//! answer the loop hands back goes to the pictures the same way, with the
//! tab's preview as it stands now, so a picture that comes after the
//! highlight moved on is not shown. The pictures' [`Answer`] becomes the
//! loop's effects: the bytes that delete the picture on the screen, the
//! bytes that show the new one at its cell, and the next step. Its line
//! goes on the message row, unless Use's countdown holds it.
//! Where a sheet, a menu or a question covers the tab, or the open tab
//! previews nothing, the picture on the screen is deleted.
//!
//! The descriptions of the fonts found and the sources each font set
//! lacks go into the shared state. Both are asked for once the terminal is
//! known, and the descriptions again whenever the fonts are found again.
//!
//! References:
//! - ADR-1201 D4: the picture of the console with the change applied, in place of the live console.
//! - ADR-1206 D2: update hands a picture to the pictures, and the loop alone asks the font helper.
//! - ADR-1205 D3: the font helper describes the font files while the TUI goes on reading keys.

use vtium_config_core::preview::kitty;
use vtium_config_core::preview::{Answer, Pictures, Place, Preview};
use vtium_config_core::ui::{Effect, Live};

use super::App;
use crate::live::helper::Helped;

impl App {
    /// Takes an answer of the font helper, and returns what the loop is to
    /// do next.
    pub(super) fn helped(&mut self, answer: Helped) -> Vec<Effect> {
        match answer {
            Helped::Unavailable(why) => {
                self.shared.pictures.unavailable(why);
                Vec::new()
            }
            Helped::Celled { font, height, cell } => {
                self.answered(|p, preview, place| p.celled(preview, place, &font, height, cell))
            }
            Helped::Pictured(result) => {
                self.answered(|p, preview, place| p.pictured(preview, place, result))
            }
            Helped::Filtered { picture, outcome } => {
                self.answered(|p, preview, place| p.filtered(preview, place, picture, outcome))
            }
            Helped::Detailed {
                font,
                height,
                result,
                cards,
            } => self.answered(|p, preview, place| {
                p.detailed(preview, place, (font, height), result, cards)
            }),
            Helped::Pointers {
                theme,
                size,
                result,
            } => {
                self.answered(|p, preview, place| p.pointered(preview, place, theme, size, result))
            }
            Helped::Summarized {
                font,
                height,
                summary,
            } => {
                self.shared.pictures.summarized(font, height, summary);
                Vec::new()
            }
            Helped::Sourced(found) => {
                self.shared.sources.extend(found);
                Vec::new()
            }
            Helped::Described(update) => {
                use vtium_config_core::discover::Update;
                match update {
                    Update::Reset(next) if self.describing.accepts_reset(next) => {
                        self.describing = next;
                        self.described_by = None;
                        self.shared.found.fonts.withdraw();
                    }
                    Update::Greeting(attempt, result) if self.describing == attempt => match result
                    {
                        Ok(pair) => {
                            if self
                                .described_by
                                .replace(pair)
                                .is_some_and(|old| old != pair)
                            {
                                self.shared.found.fonts.withdraw();
                            }
                        }
                        Err(vtium_config_core::specimen::PreviewError::Other(why)) => {
                            self.shared.say(why)
                        }
                        Err(vtium_config_core::specimen::PreviewError::Unavailable(why)) => {
                            self.shared.pictures.unavailable(why);
                            if let Some(why) = self.shared.pictures.announcement() {
                                self.shared.say(why);
                            }
                        }
                    },
                    Update::Rows(attempt, rows) if self.describing == attempt => {
                        self.shared.found.fonts.describe(rows);
                    }
                    _ => {}
                }
                Vec::new()
            }
            Helped::Nothing => {
                self.shared.pictures.unanswered();
                Vec::new()
            }
        }
    }

    /// Asks for the picture of what the open tab previews, where it is not
    /// the one asked for last, and deletes the picture on the screen where
    /// nothing previews in its place now.
    pub(super) fn preview(&mut self) -> Vec<Effect> {
        self.with_preview(|pictures, at| match at {
            Some((preview, place)) => pictures.ask(preview, place),
            None => pictures.hide(),
        })
    }

    /// Hands an answer to the pictures through `step`, with the open tab's
    /// preview as it stands now. Where nothing previews now, the picture
    /// that answer brings is not shown, and the next is asked for once
    /// something does.
    fn answered(
        &mut self,
        step: impl FnOnce(&mut Pictures, &Preview<'_>, Place) -> Answer,
    ) -> Vec<Effect> {
        self.with_preview(|pictures, at| match at {
            Some((preview, place)) => step(pictures, preview, place),
            None => {
                pictures.drawing = false;
                pictures.hide()
            }
        })
    }

    /// Runs `step` on the pictures with what the open tab previews and
    /// where, `None` where a sheet, a menu or a question covers the tab,
    /// the screen is too small, or the tab previews nothing; then turns
    /// the answer into the loop's effects. The line beside the preview
    /// follows the step, and stays as it was while the tab is covered,
    /// since the tab still draws under what covers it.
    fn with_preview(
        &mut self,
        step: impl FnOnce(&mut Pictures, Option<(&Preview<'_>, Place)>) -> Answer,
    ) -> Vec<Effect> {
        let covered = !self.nav.sheets().is_empty()
            || self.nav.menu().is_some()
            || self.nav.question().is_some()
            || self.size.too_small();
        let facts = self.facts();
        // the pictures change while the preview reads the rest of the
        // shared state
        let mut pictures = std::mem::take(&mut self.shared.pictures);
        let tab = self.tabs.get(self.nav.tab()).filter(|_| !covered);
        let wanted = tab.and_then(|t| t.preview(&self.shared));
        let cards = tab.map(|t| t.cards(&self.shared)).unwrap_or_default();
        let answer = match wanted.as_ref().and_then(|w| Some((w, w.place?))) {
            Some((wanted, place)) => {
                let preview = wanted.on(&self.shared, &facts).with_cards(&cards);
                let answer = step(&mut pictures, Some((&preview, place)));
                pictures.line = preview.line(&pictures);
                answer
            }
            None => {
                if !covered {
                    pictures.line = None;
                }
                step(&mut pictures, None)
            }
        };
        drop(wanted);
        self.shared.pictures = pictures;
        self.take_answer(answer)
    }

    /// The loop's effects for `answer`: the picture on the screen deleted,
    /// the new one shown at its cell, then the next step. Its line goes on
    /// the message row, unless Use's countdown holds it.
    fn take_answer(&mut self, answer: Answer) -> Vec<Effect> {
        let mut out = Vec::new();
        if answer.delete {
            out.push(Effect::Write(kitty::delete(kitty::IMAGE_ID)));
        }
        for n in 0..answer.delete_cards {
            out.push(Effect::Write(kitty::delete(kitty::card_id(n))));
        }
        if let Some(show) = &answer.show {
            out.push(Effect::Write(show.bytes()));
        }
        for (n, card) in answer.cards.iter().enumerate() {
            out.push(Effect::Write(card.bytes_as(kitty::card_id(n))));
        }
        if let Some(say) = answer.say
            && self.live.trying.is_none()
        {
            self.shared.say(say);
        }
        out.extend(answer.effects);
        out
    }

    /// What follows once the terminal is known: the sources each installed
    /// font set that reads lacks, and the descriptions of the fonts found.
    pub(super) fn started(&mut self) -> Vec<Effect> {
        let shared = &self.shared;
        let fonts: Vec<String> = shared
            .document()
            .installed()
            .frits
            .keys()
            .filter(|name| vtium_config_core::preview::readable(shared, name))
            .cloned()
            .collect();
        let mut out = Vec::new();
        if !fonts.is_empty() {
            out.push(Effect::Sources(fonts));
        }
        out.extend(self.describe_found());
        out
    }

    /// The font helper is asked what each font found is that it was not
    /// asked of yet: the fonts found at start, or found again.
    pub(super) fn describe_found(&mut self) -> Vec<Effect> {
        if self.shared.console.live == Live::Asking {
            return Vec::new();
        }
        let paths = self.shared.found.fonts.ask();
        if paths.is_empty() {
            return Vec::new();
        }
        // A new request supersedes any worker still answering. Include
        // every path so a reset can replace all the rows on screen.
        let fonts = &self.shared.found.fonts;
        let paths = if paths.len() == fonts.files().len() {
            paths
        } else {
            fonts.files().iter().map(|f| f.path().to_owned()).collect()
        };
        let scan = vtium_config_core::discover::Scan::new(paths);
        self.describing = scan.attempt;
        vec![Effect::Describe(scan)]
    }

    /// The pass whose answers the Fonts tab can show.
    pub fn description_attempt(&self) -> vtium_config_core::discover::Attempt {
        self.describing
    }
}
