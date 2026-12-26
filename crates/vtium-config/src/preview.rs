//! `preview FONT...` (ADR-1201 D9): each font's detailed specimen, the
//! one the TUI's Fonts view shows (ADR-1201 D4), drawn by the glyph helper
//! under its own sandbox, and printed as a picture through kitty graphics'
//! raw pixels where the terminal answers the graphics query, or as a text
//! summary otherwise. The picture marks what the font itself draws, what
//! the built-in font draws for it, and what neither draws. It writes
//! nothing but its output.
//!
//! A FONT is a frit's name, a built-in font's, or any source a frit's
//! `source=` takes, a family alone being `font:FAMILY`, as `new` takes it.
//! Each is drawn at `--size POINTS`, else vtium.conf's `font-size` where
//! it is set and not automatic, else [`POINTS`], at the density
//! [`crate::helper::density`] gives.

use std::fs::{File, OpenOptions};
use std::io::{IsTerminal, Write};
use std::os::fd::AsFd;
use std::path::Path;
use std::time::Instant;

use crate::places::Paths;
use crate::serve::FritText;
use crate::specimen::{PICTURE_MAX, PreviewError, Sample, Summary, pixel_height};
use crate::words;
use vtium_config_terminal::reply::Reply;

/// The size a font is previewed at when nothing names one.
pub const POINTS: u32 = 12;

/// The first image id `preview` gives its pictures, one id a font, so
/// each picture stays on the screen beside the one before it.
const IMAGE_BASE: u32 = 12_010;

/// The frit `font` names: a frit or a built-in font in `paths`' frits, or
/// a one-source frit of a source as `new` takes it.
/// A name a frit could bear is looked for in the frits' directory, so it
/// fails when there is none.
fn frit_for(paths: &Paths, font: &str) -> Result<FritText, String> {
    if crate::frit::RESERVED.contains(&font) {
        return crate::helper::frit_text(Path::new(""), font);
    }
    if crate::frit::valid_name(font) {
        let frits = paths.frits.as_ref().map_err(Clone::clone)?;
        if let Some(path) = crate::switch::frit_file(frits, font) {
            let layers = frits.join(vtium_font::set::layer::DIR);
            let text = crate::frit::Frit::load_in(&path, &layers)
                .map_err(|e| e.to_string())?
                .text;
            return Ok(FritText {
                name: font.to_owned(),
                text,
            });
        }
    }
    let name = match crate::commands::name_from(font) {
        n if n.is_empty() => "preview".to_owned(),
        n => n,
    };
    Ok(FritText {
        text: crate::commands::frit_from(&name, &[font.to_owned()], None, None),
        name,
    })
}

/// Whether the controlling terminal answers kitty graphics' query before
/// DA1, asked in raw mode within [`vtium_config_terminal::raw::WAIT`].
fn draws_pictures() -> bool {
    let Ok(tty) = OpenOptions::new().read(true).write(true).open("/dev/tty") else {
        return false;
    };
    answers_pictures(&tty, vtium_config_terminal::raw::deadline())
}

/// Whether the terminal behind `tty` answers kitty graphics' query before
/// DA1, asked in raw mode, by `deadline`. The replies are read through
/// [`Timed`](vtium_config_terminal::raw::Timed), which reads only once the
/// terminal has input and never past the deadline, and stops at once on a
/// terminal that hung up.
fn answers_pictures(tty: &File, deadline: Instant) -> bool {
    use vtium_config_terminal::raw::{Raw, Timed, ask};
    let query = vtium_config_terminal::query::graphics(vtium_config_tui::live::queue::QUERY_ID);
    Raw::new(tty)
        .and_then(|_raw| ask(&mut Timed::new(tty.as_fd(), deadline), &query, deadline))
        .is_ok_and(|answers| answers.replies.contains(&Reply::Graphics(true)))
}

/// A summary's words: the cell, the grid where a display was measured,
/// how much of the specimen the font draws itself, and how it makes its
/// superscripts and subscripts (ADR-1202 D14), each field after a tab.
pub fn summary_text(s: &Summary) -> String {
    let (width, height) = (s.cell.width, s.cell.height);
    let cell = match s.grid {
        Some((columns, rows)) => {
            words::cell_summary_on_console(width, height, columns, rows, s.covered, s.of)
        }
        None => words::cell_summary(width, height, s.covered, s.of),
    };
    let script = s
        .script
        .as_ref()
        .map(|made| {
            format!(
                "\t{}",
                vtium_config_core::preview::words::script_caption(made)
            )
        })
        .unwrap_or_default();
    format!("{cell}{script}")
}

/// `preview` with its arguments, writing to `out` and `err`; returns the
/// exit status: 0 when every font drew, 1 when one did not.
pub fn command(args: &[String], paths: &Paths, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let mut fonts = Vec::new();
    let mut size = None;
    let mut it = args.iter();
    while let Some(word) = it.next() {
        match word.as_str() {
            "--size" => match it.next().and_then(|s| s.parse::<u32>().ok()) {
                Some(points @ 1..=96) => size = Some(points),
                _ => return crate::cli::usage_error(err, words::PREVIEW_SIZE_RANGE),
            },
            w if w.starts_with("--") => {
                return crate::cli::usage_error(err, &words::preview_no_option(w));
            }
            w => fonts.push(w.to_owned()),
        }
    }
    if fonts.is_empty() {
        return crate::cli::usage_error(err, words::PREVIEW_NEEDS_FONT);
    }
    let conf = match crate::places::read_conf(&paths.configdir.join("vtium.conf")) {
        Ok(conf) => conf,
        Err(why) => {
            let _ = writeln!(err, "{}", words::says(&why));
            return 1;
        }
    };
    let configured = conf
        .as_deref()
        .and_then(|c| vtium_settings::setting(c, "font-size"))
        .and_then(|s| s.parse::<u32>().ok())
        .filter(|s| *s > 0);
    let points = size.or(configured).unwrap_or(POINTS);
    let displays = crate::display::displays(&paths.sys);
    let (dpi, _) = crate::helper::density(conf.as_deref(), &displays);
    let display = displays.first().map(|d| d.runs_at(conf.as_deref()));
    let height = pixel_height(points, dpi);
    let pictures = std::io::stdout().is_terminal() && draws_pictures();
    let locale = crate::helper::locale();
    let mut status = 0;
    for (n, font) in fonts.iter().enumerate() {
        let sample = frit_for(paths, font)
            .map_err(PreviewError::Other)
            .and_then(|frit| {
                crate::specimen::detail(&paths.helper, &frit, height, &locale, Vec::new())
            });
        let sample: Sample = match sample {
            Ok(sample) => sample,
            Err(PreviewError::Unavailable(why)) => {
                let _ = writeln!(out, "failed\t{font}\t{why}");
                return 1;
            }
            Err(PreviewError::Other(why)) => {
                let _ = writeln!(out, "failed\t{font}\t{why}");
                status = 1;
                continue;
            }
        };
        let summary = sample.summary(display);
        let size = words::points(points);
        let _ = writeln!(out, "{font}\t{size}\t{}", summary_text(&summary));
        if pictures {
            match sample.detailed(PICTURE_MAX) {
                Ok(p) => {
                    let id = IMAGE_BASE.saturating_add(u32::try_from(n).unwrap_or(0));
                    let _ = out.write_all(&crate::kitty::print(id, p.width, p.height, &p.rgba));
                    let _ = out.write_all(b"\r\n");
                }
                Err(why) => {
                    let _ = writeln!(out, "failed\t{font}\t{why}");
                    status = 1;
                }
            }
        }
    }
    status
}

#[cfg(test)]
#[expect(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "a test fails by panicking"
)]
mod tests {
    use std::io::Read;
    use std::os::unix::fs::OpenOptionsExt;
    use std::sync::mpsc;
    use std::time::Duration;

    use rustix::pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt};

    use super::*;

    /// A pty's master and its slave, which stands for the controlling
    /// terminal.
    fn pair() -> (File, File) {
        let master =
            openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY | OpenptFlags::CLOEXEC).unwrap();
        grantpt(&master).unwrap();
        unlockpt(&master).unwrap();
        let name = ptsname(&master, Vec::new()).unwrap();
        let slave = OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(rustix::fs::OFlags::NOCTTY.bits() as i32)
            .open(name.to_str().unwrap())
            .unwrap();
        (File::from(master), slave)
    }

    /// [`answers_pictures`] on the slave of a pty whose terminal writes
    /// `answer` once it has read the query and DA1, and then stays silent
    /// with the pty open. The wait on the answer is bounded only so that a
    /// read that never ends fails the test instead of hanging it.
    fn asked(answer: &'static [u8]) -> bool {
        let (mut master, slave) = pair();
        let terminal = std::thread::spawn(move || {
            let mut heard = Vec::new();
            let mut buf = [0u8; 256];
            while !heard.ends_with(vtium_config_terminal::query::DA1) {
                let n = master.read(&mut buf).unwrap();
                heard.extend_from_slice(buf.get(..n).unwrap_or_default());
            }
            master.write_all(answer).unwrap();
            master
        });
        let (sent, got) = mpsc::channel();
        std::thread::spawn(move || {
            let deadline = vtium_config_terminal::raw::deadline();
            let _ = sent.send(answers_pictures(&slave, deadline));
            slave
        });
        let pictures = got
            .recv_timeout(Duration::from_secs(10))
            .expect("the ask ends by its deadline");
        drop(terminal.join().unwrap());
        pictures
    }

    /// A terminal that answers the graphics query before DA1 draws
    /// pictures.
    #[test]
    fn a_terminal_that_answers_the_query_draws_pictures() {
        assert!(asked(b"\x1b_Gi=31;OK\x1b\\\x1b[?62;22;4c"));
    }

    /// A terminal that answers DA1 alone draws no pictures.
    #[test]
    fn a_terminal_that_answers_only_da1_draws_none() {
        assert!(!asked(b"\x1b[?62;22c"));
    }

    /// A terminal that answers nothing draws no pictures, and the ask
    /// ends at its deadline: the read waits for input through
    /// [`vtium_config_terminal::raw::Timed`], so it needs no timeout of
    /// the raw mode's own.
    #[test]
    fn a_silent_terminal_draws_none_and_the_ask_ends() {
        assert!(!asked(b""));
    }
}
