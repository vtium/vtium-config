//! What the font helper's steps and the previews read of this machine: the
//! density a size in points is drawn at, the locale the specimen's lines
//! follow, the font set the font helper takes for a font's name, and the
//! previews' facts for a document.
//!
//! References:
//! - ADR-1200 D17: the density's order, `display-dpi` first, then the display's own, then 96.
//! - ADR-1201 D4: the preview of a font set, a built-in font or a font file, drawn by the font helper.

use std::path::Path;

use vtium_config_core::preview;

use super::words;
use crate::display::Display;
use crate::frit::{Frit, RESERVED};

/// Where the density pictures are drawn at came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DpiFrom {
    Conf,
    Edid,
    Assumed,
}

/// The density pictures are drawn at, in dots per inch: vtium.conf's
/// `display-dpi` where `conf` sets it within the bounds the console
/// believes; else the lowest density of `displays`, each one's measured at
/// the mode `conf` sets for it, or 96 where its EDID states no size; else
/// 96, as the console assumes.
///
/// References:
/// - ADR-1200 D17: the density and its order, and the lowest density where several displays share one grid.
pub fn density(conf: Option<&str>, displays: &[Display]) -> (u32, DpiFrom) {
    use vtium_platform::display::{DPI_ASSUMED, DPI_MAX, DPI_MIN};
    let set = conf
        .and_then(|c| vtium_settings::setting(c, "display-dpi"))
        .and_then(|d| d.parse::<u32>().ok())
        .filter(|d| (DPI_MIN..=DPI_MAX).contains(&f64::from(*d)));
    if let Some(dpi) = set {
        return (dpi, DpiFrom::Conf);
    }
    let assumed = format!("{DPI_ASSUMED}").parse::<u32>().unwrap_or(96);
    displays
        .iter()
        .map(|d| match d.dpi_at(d.runs_at(conf)) {
            Some(dpi) => (dpi, DpiFrom::Edid),
            None => (assumed, DpiFrom::Assumed),
        })
        .min_by_key(|(dpi, _)| *dpi)
        .unwrap_or((assumed, DpiFrom::Assumed))
}

/// The size in pixels that holds the grid `displays` mirror under the
/// vtium.conf `conf`: the smallest width and the smallest height of the
/// modes they run at. The console takes its grid and its automatic size
/// from the same two sides. `None` where no display is connected.
///
/// References:
/// - ADR-1401 D1: the displays of one head mirror one grid.
pub fn mirrored(conf: Option<&str>, displays: &[Display]) -> Option<(u32, u32)> {
    displays
        .iter()
        .map(|d| d.runs_at(conf))
        .reduce(|a, b| (a.0.min(b.0), a.1.min(b.1)))
}

/// The locale the specimen's lines and the built-in font follow: `LC_ALL`,
/// else `LC_CTYPE`, else `LANG`, as the console reads it.
pub fn locale() -> String {
    locale_of(&|k| std::env::var(k).ok())
}

/// The locale [`locale`] reads from `env`.
fn locale_of(env: &dyn Fn(&str) -> Option<String>) -> String {
    ["LC_ALL", "LC_CTYPE", "LANG"]
        .iter()
        .find_map(|k| env(k).filter(|v| !v.is_empty()))
        .unwrap_or_default()
}

/// The name the font set takes that draws a built-in font or a font file
/// alone: a font set's name, never a built-in set's.
const SPECIMEN_FRIT: &str = "vtium-config-specimen";

/// The font set that `font` names, as the font helper takes it: one that
/// draws the font file at that path alone, for the Fonts tab's preview;
/// the font set of that name in `frits`; or one that draws the built-in
/// font of that name. The font helper refuses a font set named for a
/// built-in set, so a built-in font's set and a font file's take a name
/// of their own.
pub fn frit_text(frits: &Path, font: &str) -> Result<crate::serve::FritText, String> {
    // a font file the Fonts tab previews, drawn alone
    if preview::is_file(font) {
        let source = crate::discover::source_of(Path::new(font))
            .ok_or_else(|| words::unpreviewable(&crate::onscreen::text(font)))?;
        return Ok(crate::serve::FritText {
            name: SPECIMEN_FRIT.to_owned(),
            text: format!("source={source}\n"),
        });
    }
    if RESERVED.contains(&font) {
        return Ok(crate::serve::FritText {
            name: SPECIMEN_FRIT.to_owned(),
            text: format!("source=builtin:{font}\n"),
        });
    }
    let path = crate::switch::frit_file(frits, font).ok_or_else(|| words::no_font_set(font))?;
    let text = Frit::load_in(&path, &frits.join(vtium_font::set::layer::DIR))
        .map_err(|e| e.to_string())?
        .text;
    Ok(crate::serve::FritText {
        name: font.to_owned(),
        text,
    })
}

/// What the previews read of this machine for the vtium.conf `conf`, on
/// `displays`, in `locale`, for the console's terminal `head`: the density,
/// and the size the displays share under `conf`'s `mode` lines.
pub fn machine(
    conf: &str,
    displays: &[Display],
    locale: &str,
    head: Option<&str>,
) -> preview::Machine {
    preview::Machine {
        densities: displays
            .iter()
            .map(|d| preview::DisplayDpi {
                connector: d.connector.clone(),
                card: d.card.clone(),
                measured: d.dpi_at(d.runs_at(Some(conf))),
            })
            .collect(),
        dpi: density(Some(conf), displays).0,
        locale: locale.to_owned(),
        display: mirrored(Some(conf), displays),
        head: head.map(str::to_owned),
    }
}

#[cfg(test)]
#[expect(clippy::expect_used, reason = "a test fails by panicking")]
mod tests {
    use super::*;

    #[test]
    fn display_dpi_outside_the_console_s_bounds_is_not_used() {
        let none = &[];
        assert_eq!(
            density(Some("display-dpi=150\n"), none),
            (150, DpiFrom::Conf)
        );
        assert_eq!(
            density(Some("display-dpi=1000\n"), none),
            (1000, DpiFrom::Conf)
        );
        for outside in [
            "display-dpi=1001\n",
            "display-dpi=19\n",
            "display-dpi=lots\n",
        ] {
            assert_eq!(density(Some(outside), none), (96, DpiFrom::Assumed));
        }
        assert_eq!(density(None, none), (96, DpiFrom::Assumed));
        // a display's EDID comes after display-dpi and before the
        // assumption
        let displays = [Display::of((2560, 1440), Some((600, 340)))];
        assert_eq!(density(None, &displays), (108, DpiFrom::Edid));
        assert_eq!(
            density(Some("display-dpi=150\n"), &displays),
            (150, DpiFrom::Conf)
        );
    }

    /// Several displays mirror one grid, so the lowest density converts
    /// the points and the smallest width and height hold the grid,
    /// whichever display sysfs names first. A display that states no size
    /// counts as 96 dots per inch.
    #[test]
    fn several_displays_take_the_lowest_density_and_the_smallest_sides() {
        // a laptop's panel, and a KVM device that states 71 by 40 cm
        let panel = Display::of((1920, 1080), Some((340, 190)));
        let kvm = Display::of((1920, 1080), Some((710, 400)));
        let silent = Display::of((1280, 1200), None);
        for displays in [
            [panel.clone(), kvm.clone(), silent.clone()],
            [silent.clone(), kvm, panel.clone()],
        ] {
            assert_eq!(density(None, &displays), (69, DpiFrom::Edid));
            let facts = machine("", &displays, "C", None);
            assert_eq!(facts.dpi, 69);
            assert_eq!(facts.display, Some((1280, 1080)));
        }
        for displays in [[panel.clone(), silent.clone()], [silent, panel]] {
            assert_eq!(density(None, &displays), (96, DpiFrom::Assumed));
        }
    }

    #[test]
    fn the_locale_is_lc_all_then_lc_ctype_then_lang() {
        let env = |set: &'static [(&'static str, &'static str)]| {
            move |k: &str| {
                set.iter()
                    .find(|(n, _)| *n == k)
                    .map(|(_, v)| (*v).to_owned())
            }
        };
        assert_eq!(
            locale_of(&env(&[
                ("LANG", "de_DE.UTF-8"),
                ("LC_CTYPE", "ja_JP.UTF-8")
            ])),
            "ja_JP.UTF-8"
        );
        assert_eq!(
            locale_of(&env(&[("LC_ALL", "ta_IN.UTF-8"), ("LANG", "C")])),
            "ta_IN.UTF-8"
        );
        // an empty value is not set
        assert_eq!(locale_of(&env(&[("LC_ALL", ""), ("LANG", "C")])), "C");
        assert_eq!(locale_of(&env(&[])), "");
    }

    /// The font set that draws a font file alone names the file by its
    /// kind, and a file whose name holds a control character is not
    /// previewed, since it would end the source line and start another.
    #[test]
    fn a_font_file_s_preview_frit_names_the_file_alone() {
        let frits = Path::new("/etc/vtium/fonts");
        for (file, source) in [
            ("/f/a.ttf", "source=outline:/f/a.ttf\n"),
            ("/f/b.bdf.gz", "source=bdf:/f/b.bdf.gz\n"),
            ("/f/c.psf.gz", "source=file:/f/c.psf.gz\n"),
            ("/f/d.hex", "source=hex:/f/d.hex\n"),
        ] {
            let frit = frit_text(frits, file).expect("a frit");
            assert_eq!(frit.text, source);
            assert_eq!(frit.name, SPECIMEN_FRIT);
        }
        let why = frit_text(frits, "/f/x\nsource=kbd:y.ttf").expect_err("refused");
        assert!(why.contains("control character"), "{why}");
    }

    /// A font set reads `#` as the start of a comment and drops blanks at
    /// a line's end, so a font file whose name holds a `#` or ends in a
    /// blank is not previewed: its `source=` line would name another file.
    /// A blank inside the name is kept.
    #[test]
    fn a_font_file_whose_name_a_font_set_cannot_hold_is_not_previewed() {
        let frits = Path::new("/etc/vtium/fonts");
        for file in [
            "/home/u/.local/share/fonts/C#Mono.ttf",
            "/f/a.ttf ",
            "/f/b.ttf\u{a0}",
        ] {
            let why = frit_text(frits, file).expect_err(file);
            assert_eq!(
                why,
                words::unpreviewable(&crate::onscreen::text(file)),
                "{file:?}"
            );
        }
        let frit = frit_text(frits, "/f/My Font.ttf").expect("a frit");
        assert_eq!(frit.text, "source=outline:/f/My Font.ttf\n");
    }

    /// A built-in font draws through a font set of its own name, and a font
    /// set that is not installed is named in the error.
    #[test]
    fn a_built_in_font_draws_alone_and_a_missing_font_set_says_so() {
        let frits = Path::new("/nonexistent");
        let frit = frit_text(frits, "vtium-builtin").expect("a frit");
        assert_eq!(frit.text, "source=builtin:vtium-builtin\n");
        assert_eq!(frit.name, SPECIMEN_FRIT);
        assert_eq!(
            frit_text(frits, "proof").map(|f| f.text),
            Err(words::no_font_set("proof"))
        );
    }

    /// The previews' display is the mode the document's `mode` line picks
    /// for the first display, where the display offers it, and the density
    /// follows `display-dpi`.
    #[test]
    fn the_machine_s_facts_follow_the_document_s_mode_and_density() {
        let mut first = Display::of((1920, 1080), Some((600, 340)));
        first.modes.push((1280, 720));
        let displays = [first];
        let facts = machine("", &displays, "C", Some("console"));
        assert_eq!(facts.display, Some((1920, 1080)));
        assert_eq!(facts.dpi, 81);
        assert_eq!(facts.head.as_deref(), Some("console"));
        let facts = machine("mode = 1280x720\ndisplay-dpi = 150\n", &displays, "C", None);
        assert_eq!(facts.display, Some((1280, 720)));
        assert_eq!(facts.dpi, 150);
        // a mode the display does not offer leaves its preferred mode
        let facts = machine("mode = 800x600\n", &displays, "C", None);
        assert_eq!(facts.display, Some((1920, 1080)));
        assert_eq!(machine("", &[], "C", None).display, None);
    }
}
