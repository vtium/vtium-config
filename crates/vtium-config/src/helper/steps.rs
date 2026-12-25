//! The font helper's steps, each on a thread of its own, so the TUI goes on
//! reading keys while the font helper measures a font, draws a picture or
//! describes the fonts found. Each step sends its answer back through the
//! loop's [`Back`].
//!
//! [`Kept`] keeps the last cell and the last picture drawn without an
//! effect. Moving the Effects tab's highlight asks for the same cell and
//! the same sample screen each time, so the font helper measures and draws
//! once, and each new effect costs only its color table and the mapping of
//! the pixels.
//!
//! References:
//! - ADR-1201 D3: the font helper draws and describes fonts, never the TUI's own process.
//! - ADR-1201 D4: the picture of the console drawn while the TUI goes on reading keys.
//! - ADR-1205 D8: the Effects tab's picture drawn through the effect, as the console's CPU path draws a frame.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use vtium_config_core::found::cache::Cache;
use vtium_config_core::preview::Cell;
use vtium_config_core::specimen::{Helper, Picture, PreviewError, Shot, Sources};
use vtium_config_tui::live::machine::{Back, Helped};

use super::facts::frit_text;
use super::words;

/// What the steps read: the font sets' folder, the font helper, the locale
/// the specimen's lines follow, the folder the color maps are read from,
/// the user whose files the trust rule accepts, the file that keeps the
/// fonts' descriptions, and what the last steps drew.
#[derive(Clone)]
pub struct Tools {
    pub frits: PathBuf,
    pub helper: Helper,
    pub locale: String,
    pub looks: PathBuf,
    pub euid: u32,
    /// The file that keeps the fonts' descriptions between runs, or `None`
    /// where vtium-config keeps none.
    pub fonts_cache: Option<PathBuf>,
    pub kept: Arc<Mutex<Kept>>,
}

/// The last cell the font helper gave and the last picture it drew without
/// an effect, each with what it was asked for.
#[derive(Default)]
pub struct Kept {
    cell: Option<(crate::serve::FritText, u32, (Cell, u32))>,
    picture: Option<(Shot, Picture)>,
}

/// How many descriptions the describing thread sends the loop at once.
const DESCRIBED_AT_ONCE: usize = 32;

/// How long the describing thread holds descriptions before it sends
/// those it has.
const DESCRIBED_WAIT: Duration = Duration::from_millis(250);

/// How many new descriptions the describing thread keeps before it writes
/// the cache, so a person who quits during the first start's long wait
/// keeps most of what the font helper said.
const DESCRIBED_PER_SAVE: usize = 512;

#[expect(
    clippy::disallowed_methods,
    reason = "the describing thread sends what it has at most a quarter second apart, and this is where time enters"
)]
fn now() -> Instant {
    Instant::now()
}

/// Only a definite refusal stops previews for the session. Keep failures
/// of one start or one file with the request that produced them.
fn preview<T>(
    result: Result<T, PreviewError>,
    answer: impl FnOnce(Result<T, String>) -> Helped,
) -> Helped {
    match result {
        Err(PreviewError::Unavailable(why)) => Helped::Unavailable(why),
        Err(PreviewError::Other(why)) => answer(Err(why)),
        Ok(value) => answer(Ok(value)),
    }
}

impl Tools {
    /// Forgets the kept cell and picture: an install can write font sets,
    /// so a font set of the same name may no longer draw what was kept.
    pub fn forget(&self) {
        if let Ok(mut kept) = self.kept.lock() {
            *kept = Kept::default();
        }
    }

    /// The character cell of `font` at `height`, sent as
    /// [`Helped::Celled`].
    pub fn cell(&self, font: String, draft: Option<Arc<str>>, height: u32, back: &Back) {
        let tools = self.clone();
        let back = back.clone();
        std::thread::spawn(move || {
            let cell = tools.measured(&font, draft.as_deref(), height);
            back.send(preview(cell, |cell| Helped::Celled { font, height, cell }));
        });
    }

    /// The picture `shot` names, sent as [`Helped::Pictured`], or as
    /// [`Helped::Filtered`] where it names an effect.
    pub fn picture(&self, shot: Shot, back: &Back) {
        let tools = self.clone();
        let back = back.clone();
        std::thread::spawn(move || back.send(tools.painted(&shot)));
    }

    /// The detailed specimen of `font` at `height` in at most `max`
    /// pixels, its summary counted on `display`, and the picture of each
    /// script card of `cards`, drawn by the same font helper, sent as
    /// [`Helped::Detailed`].
    pub fn specimen(
        &self,
        font: String,
        height: u32,
        (max, display): ((u32, u32), (u32, u32)),
        (extra, cards): (String, Vec<crate::specimen::CardAsk>),
        back: &Back,
    ) {
        let tools = self.clone();
        let back = back.clone();
        std::thread::spawn(move || {
            let sample = frit_text(&tools.frits, &font)
                .map_err(PreviewError::Other)
                .and_then(|frit| {
                    let limit = |(w, h): (u32, u32)| (w.min(display.0), h.min(display.1));
                    let mut cards = cards;
                    for card in &mut cards {
                        card.max = limit(card.max);
                    }
                    crate::specimen::font_sample(
                        &tools.helper,
                        &frit,
                        height,
                        &tools.locale,
                        limit(max),
                        (extra, cards),
                    )
                });
            back.send(preview(sample, |sample| {
                let cards = sample.as_ref().map(|s| s.cards()).unwrap_or_default();
                let result = sample.and_then(|s| Ok((s.detailed(max)?, s.summary(Some(display)))));
                Helped::Detailed {
                    font,
                    height,
                    result,
                    cards,
                }
            }));
        });
    }

    /// The summary of `font` at `height` counted on `display`, for a
    /// terminal that shows no pictures, sent as [`Helped::Summarized`].
    pub fn summary(&self, font: String, height: u32, display: (u32, u32), back: &Back) {
        let tools = self.clone();
        let back = back.clone();
        std::thread::spawn(move || {
            let summary = frit_text(&tools.frits, &font)
                .map_err(PreviewError::Other)
                .and_then(|frit| {
                    crate::specimen::sample(&tools.helper, &frit, height, &tools.locale)
                        .map(|s| s.summary(Some(display)))
                });
            back.send(preview(summary, |summary| Helped::Summarized {
                font,
                height,
                summary,
            }));
        });
    }

    /// The helper draws the pointer card at preview resolution. Its
    /// [`Helped::Pointers`] reply keeps the console size for the caption.
    pub fn pointers(&self, theme: PathBuf, size: u32, max: (u32, u32), back: &Back) {
        let helper = self.helper.clone();
        let back = back.clone();
        std::thread::spawn(move || {
            let result = crate::specimen::pointers::card(&helper, &theme, size, max);
            back.send(preview(result, |result| Helped::Pointers {
                theme,
                size,
                result,
            }));
        });
    }

    /// The sources each of the font sets `fonts` lacks or refuses, read
    /// through the active fonts of the batch the console reads, sent as
    /// [`Helped::Sourced`].
    ///
    /// References:
    /// - ADR-1205 D4: the console draws only from the active fonts.
    pub fn sources(&self, fonts: Vec<String>, back: &Back) {
        let tools = self.clone();
        let back = back.clone();
        std::thread::spawn(move || {
            let active = installed_active();
            back.send(Helped::Sourced(find_sources(
                &tools.frits,
                &tools.helper,
                Some(&active),
                &fonts,
            )));
        });
    }

    /// What each of the font files `paths` is, sent as
    /// [`Helped::Described`]. The files the cache in `self.fonts_cache`
    /// already knows, unchanged since an earlier run, go first and at
    /// once. The font helper describes the rest, which go 32 at a time, or
    /// sooner once a quarter second has passed since the last went, so the
    /// list fills in steps without a redraw for each file. Its answers are
    /// kept in the cache for the next run, which is written every 512 new
    /// answers and before the last answer goes, so a run that starts once
    /// every answer came finds them all kept.
    pub fn describe(&self, paths: Vec<PathBuf>, back: &Back) {
        let helper = self.helper.clone();
        let file = self.fonts_cache.clone();
        let back = back.clone();
        std::thread::spawn(move || {
            let mut cache = file.map(Cache::open).unwrap_or_default();
            let sorted = cache.sort(&paths);
            let asked: Vec<PathBuf> = sorted.unknown.iter().map(|(p, _)| p.clone()).collect();
            let mut batch = sorted.known;
            if !asked.is_empty() && !batch.is_empty() {
                back.send(Helped::Described(std::mem::take(&mut batch)));
            }
            let mut stamps = sorted.unknown.into_iter();
            let mut left = asked.len();
            let mut unsaved = 0usize;
            let mut sent = now();
            crate::discover::describe_each(&helper, &asked, &mut |answer| {
                left = left.saturating_sub(1);
                if let Some((path, stamp)) = stamps.next() {
                    cache.put(&path, stamp, &answer);
                    batch.push((path, answer));
                }
                unsaved = unsaved.saturating_add(1);
                if left > 0 && unsaved >= DESCRIBED_PER_SAVE {
                    let _ = cache.save();
                    unsaved = 0;
                }
                let due = batch.len() >= DESCRIBED_AT_ONCE
                    || now().duration_since(sent) >= DESCRIBED_WAIT;
                if left > 0 && due {
                    back.send(Helped::Described(std::mem::take(&mut batch)));
                    sent = now();
                }
            });
            // a cache that cannot be written costs only the next start's
            // wait
            let _ = cache.save();
            if !batch.is_empty() {
                back.send(Helped::Described(batch));
            }
        });
    }

    /// Ask for the same set when measuring and drawing. Resolve a draft's
    /// layers from the same directory as an installed set's.
    fn preview_set(
        &self,
        font: &str,
        draft: Option<&str>,
    ) -> Result<crate::serve::FritText, String> {
        let Some(text) = draft else {
            return frit_text(&self.frits, font);
        };
        let layers = self.frits.join(vtium_font::set::layer::DIR);
        let expanded = vtium_font::set::layer::expand(text, &mut |name| {
            crate::frit::read_layer(&layers, name)
        });
        Ok(crate::serve::FritText {
            name: font.to_owned(),
            text: expanded.text,
        })
    }

    /// The cell of `font` at `height`, kept where the last measure asked
    /// the same, else from the font helper, which is then kept.
    fn measured(
        &self,
        font: &str,
        draft: Option<&str>,
        height: u32,
    ) -> Result<(Cell, u32), PreviewError> {
        let frit = self.preview_set(font, draft)?;
        if let Ok(k) = self.kept.lock()
            && let Some((f, h, cell)) = &k.cell
            && f == &frit
            && *h == height
        {
            return Ok(*cell);
        }
        let cell = crate::specimen::own_cell(&self.helper, &frit, height)?;
        if let Ok(mut k) = self.kept.lock() {
            k.cell = Some((frit, height, cell));
        }
        Ok(cell)
    }

    /// The answer for the picture `shot` asks for: the picture the font
    /// helper draws without the shot's effect, kept so that a shot that
    /// differs from the last only in its effect is not drawn again, and
    /// where the shot carries an effect, that picture drawn through it,
    /// with what became of the effect.
    fn painted(&self, shot: &Shot) -> Helped {
        let plain = Shot {
            filter: None,
            ..shot.clone()
        };
        let again = self
            .kept
            .lock()
            .ok()
            .and_then(|k| k.picture.clone())
            .filter(|(s, _)| *s == plain)
            .map(|(_, p)| p);
        let painted = match again {
            Some(picture) => Ok(picture),
            None => {
                let painted = self
                    .preview_set(&plain.font, plain.draft.as_deref())
                    .map_err(PreviewError::Other)
                    .and_then(|frit| crate::specimen::screen(&self.helper, &frit, &plain));
                if let (Ok(picture), Ok(mut k)) = (&painted, self.kept.lock()) {
                    k.picture = Some((plain, picture.clone()));
                }
                painted
            }
        };
        match (painted, &shot.filter) {
            (Ok(mut picture), Some(filtered)) => {
                let outcome = crate::specimen::through(
                    &mut picture,
                    filtered,
                    &self.looks,
                    &vtium_settings::Trust::running_as(self.euid),
                    vtium_settings::cullet::Rule::running_as(self.euid),
                );
                Helped::Filtered { picture, outcome }
            }
            (painted, _) => preview(painted, Helped::Pictured),
        }
    }
}

/// The sources each font set of `names` in `frits` lacks or refuses, or
/// why it draws nothing, each asked of a fresh font helper.
fn find_sources(
    frits: &Path,
    helper: &Helper,
    active: Option<&vtium_settings::batch::Batch>,
    names: &[String],
) -> Vec<(String, Sources)> {
    let texts: Vec<(String, Result<crate::serve::FritText, String>)> = names
        .iter()
        .map(|n| (n.clone(), frit_text(frits, n)))
        .collect();
    let readable: Vec<crate::serve::FritText> = texts
        .iter()
        .filter_map(|(_, t)| t.as_ref().ok().cloned())
        .collect();
    let mut answers = crate::specimen::sources_through(helper, active, readable).into_iter();
    texts
        .into_iter()
        .map(|(name, text)| {
            let found = match text {
                Ok(_) => answers
                    .next()
                    .unwrap_or_else(|| Sources::Unknown(words::FONT_HELPER_NO_ANSWER.to_owned())),
                Err(why) => Sources::DrawsNothing(why, Vec::new()),
            };
            (name, found)
        })
        .collect()
}

/// The active fonts of the batch the console reads, at this machine's
/// places ([`vtium_config_core::places::system_batch_places`]): the
/// installed batch file, read as root reads it, or the list of a fresh
/// install where there is none. The system console runs as root, so the
/// request names account 0, and a font file the person owns fails here as
/// it fails on the console.
///
/// References:
/// - ADR-1205 D4: one batch, which the console reads, and a resource passes the trust rule only when root owns it and every folder above it.
fn installed_active() -> vtium_settings::batch::Batch {
    let places = vtium_config_core::places::system_batch_places();
    let read = vtium_settings::batch::Batch::system(&places, &vtium_settings::Trust::running_as(0));
    read.batch
}

#[cfg(test)]
#[expect(clippy::expect_used, reason = "a test fails by panicking")]
mod tests {
    use super::*;

    /// A font set that cannot be read draws nothing, and says why, without
    /// asking the font helper about it.
    #[test]
    fn a_font_set_that_does_not_read_draws_nothing_and_says_why() {
        let helper = Helper::at("/nonexistent/vtium-config");
        let found = find_sources(
            Path::new("/nonexistent"),
            &helper,
            None,
            &["proof".to_owned()],
        );
        assert_eq!(
            found,
            [(
                "proof".to_owned(),
                Sources::DrawsNothing(words::no_font_set("proof"), Vec::new())
            )]
        );
    }

    /// The machine's steps read the machine where a test lays it out: the
    /// administrator's vtlooks, which a picture drawn through an effect
    /// reads, from the test's system configuration directory, and the
    /// batch the console reads, whose active fonts the sources step asks
    /// about, from that directory and the test's root. With no batch file
    /// there, that batch is the list of a fresh install from the root's
    /// folders. A test build takes both places from the environment, so
    /// the test runs itself again in a child that has them set, on a
    /// machine whose folders are all missing.
    #[test]
    fn the_steps_read_the_machine_where_the_test_lays_it_out() {
        use vtium_config_core::places::{SYSTEM_CONFIGDIR, SYSTEM_ROOT};
        let exe = std::env::current_exe().expect("the test knows its own path");
        let root = exe
            .parent()
            .expect("a folder")
            .join("vtium-config-steps-machine");
        let (etc, machine) = (root.join("etc"), root.join("machine"));
        if std::env::var_os(SYSTEM_ROOT).is_none() {
            let test = concat!(
                module_path!(),
                "::the_steps_read_the_machine_where_the_test_lays_it_out"
            );
            let test = test.split_once("::").map_or(test, |(_, t)| t);
            let out = std::process::Command::new(&exe)
                .args([test, "--exact"])
                .env(SYSTEM_CONFIGDIR, &etc)
                .env(SYSTEM_ROOT, &machine)
                .output()
                .expect("the test binary runs");
            let said = String::from_utf8_lossy(&out.stdout);
            assert!(
                out.status.success() && said.contains("1 passed"),
                "{said}{}",
                String::from_utf8_lossy(&out.stderr)
            );
            return;
        }
        let paths = vtium_config_core::places::Paths {
            configdir: etc.clone(),
            frits: Ok(etc.join("fonts")),
            drafts: root.join("drafts"),
            sudo: "sudo".into(),
            vtium: "vtium".into(),
            helper: Helper::at("/nonexistent/vtium-config"),
            sys: root.join("sys"),
        };
        let roots = vtium_platform::listing::Roots {
            sys: root.join("sys"),
            udev_data: root.join("udev"),
        };
        let machine_helper = crate::helper::Helper::new(paths, roots, root.join("control"), None);
        assert_eq!(machine_helper.tools.looks, etc.join("looks"));
        let active = installed_active();
        assert!(!active.entries().is_empty());
        for vtium_settings::batch::Entry::Path(path) in active.entries() {
            assert!(path.starts_with(&machine), "{}", path.display());
        }
    }

    /// A step whose font set does not read answers why through the loop's
    /// way back, from the step's own thread.
    #[test]
    fn a_step_answers_through_the_way_back_from_its_own_thread() {
        let tools = Tools {
            frits: PathBuf::from("/nonexistent"),
            helper: Helper::at("/nonexistent/vtium-config"),
            locale: String::new(),
            looks: PathBuf::from("/nonexistent"),
            euid: 0,
            fonts_cache: None,
            kept: Arc::default(),
        };
        let (sent, came) = std::sync::mpsc::channel();
        let back = Back::new(Some(Arc::new(move || {
            let _ = sent.send(());
        })));
        tools.cell("proof".to_owned(), None, 16, &back);
        came.recv_timeout(Duration::from_secs(10))
            .expect("the step answers");
        assert_eq!(
            back.take(),
            [Helped::Celled {
                font: "proof".to_owned(),
                height: 16,
                cell: Err(words::no_font_set("proof")),
            }]
        );
    }
}
