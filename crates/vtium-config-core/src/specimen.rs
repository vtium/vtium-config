//! A size's specimen (ADR-1201 D4): a few lines of Latin and box drawing
//! in a frit at the pixel height a size gives, as an RGBA picture.
//!
//! The glyph engine runs where the console runs it, in the helper the
//! console starts, `vtium-config serve`, under the helper's own sandbox:
//! [`draw`] starts it, asks it for the frit's cell at the height, then for
//! the specimen's characters at that cell, and lays out the glyphs it
//! answers with. The TUI's process parses no font, only the glyph chunk
//! format the console reads, through vtium-font's reader. The helper is
//! given [`HELPER_WAIT`] to answer, and is ended past it.
//!
//! The detailed specimen ends with a line of superscripts and subscripts,
//! [`SCRIPT_LINE`] (ADR-1202 D14). Its small glyphs come from the helper,
//! which makes them as it makes the console's, and the helper says how it
//! made them, which the summary carries for the caption.
//!
//! [`pointers`] draws a pointer theme's pointers the same way, through the
//! same font helper, for the Looks tab's card of a pointer theme.

pub mod pointers;

use std::ffi::OsString;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::Arc;
use std::sync::mpsc;
use std::time::Duration;

use vtium_font::set::{Set, SetFace, builtin, builtin_name};
use vtium_font::{Cell, Face, Format, Script, Style, Variant, Width};

use crate::made::Made;
use crate::needs::Differs;
use crate::serve::{
    ASK, ASK_MADE, DrawsNothing, FRAME_BYTES_MAX, FRAME_DONE, FRAME_DRAWS_NOTHING, FRAME_FAILED,
    FRAME_GLYPHS, FRAME_MADE, FRAME_NO_OWN_CELL, FRAME_OUTLINE_CELL, FRAME_OWN_CELL, FRAME_SANDBOX,
    FRAME_SOURCES, FRAME_WARNING, FritText, LeftOut, OWN_CELL, SOURCES, ServeRequest,
};

/// The specimen's lines in every locale: Latin, digits and box drawing.
pub const LINES: [&str; 3] = [
    "The quick brown fox jumps", // not on screen: a specimen line, drawn for its characters
    "over the lazy dog 0123456789", // not on screen: a specimen line, drawn for its characters
    "┌──┬──┐ ├──┼──┤ └──┴──┘ ░▒▓█",
];

/// A line in the locale's script or letters, by the locale's language, as
/// `LANG` writes it before `_`, `.` or `@`. Each is a sentence that holds
/// the letters a reader of the language looks for. Only scripts whose
/// characters each take cells of their own are here: a script that joins
/// or stacks its letters, such as Arabic, Hebrew's points, Thai or
/// Devanagari, needs the specimen to shape clusters, which it does not
/// yet, so those locales get no line.
const LOCALE_LINES: [(&[&str], &str); 13] = [
    (
        &["ru", "uk", "be", "bg", "mk", "sr", "kk", "ky", "mn", "tg"],
        "Съешь же ещё этих мягких французских булок", // not on screen: a specimen line, drawn for its characters
    ),
    (&["el"], "Ξεσκεπάζω την ψυχοφθόρα βδελυγμία"), // not on screen: a specimen line, drawn for its characters
    (&["ja"], "いろはにほへと ちりぬるを 漢字"), // not on screen: a specimen line, drawn for its characters
    (&["zh"], "我能吞下玻璃而不伤身体"),
    (&["ko"], "다람쥐 헌 쳇바퀴에 타고파"), // not on screen: a specimen line, drawn for its characters
    (&["de"], "Zwölf Boxkämpfer jagen Viktor quer über den Deich"), // not on screen: a specimen line, drawn for its characters
    (
        &["fr"],
        "Voix ambiguë d'un cœur qui au zéphyr préfère les jattes", // not on screen: a specimen line, drawn for its characters
    ),
    (
        &["es"],
        "El pingüino Wenceslao hizo kilómetros bajo la lluvia", // not on screen: a specimen line, drawn for its characters
    ),
    (&["pt"], "Luís argüia à Júlia que brações, fé, chá, óxido"), // not on screen: a specimen line, drawn for its characters
    (&["pl"], "Pchnąć w tę łódź jeża lub ośm skrzyń fig"), // not on screen: a specimen line, drawn for its characters
    (&["cs", "sk"], "Příliš žluťoučký kůň úpěl ďábelské ódy"), // not on screen: a specimen line, drawn for its characters
    (&["tr"], "Pijamalı hasta yağız şoföre çabucak güvendi"), // not on screen: a specimen line, drawn for its characters
    (&["vi"], "Tiếng Việt có dấu: đ ơ ư ă â ê ô"), // not on screen: a specimen line, drawn for its characters
];

/// The specimen's lines for `locale`, as `LANG` or `LC_ALL` names it:
/// [`LINES`], then the locale's line where it has one.
pub fn lines(locale: &str) -> Vec<&'static str> {
    let language = locale.split(['_', '.', '@']).next().unwrap_or_default();
    let own = LOCALE_LINES
        .iter()
        .find(|(languages, _)| languages.contains(&language))
        .map(|(_, line)| *line);
    LINES.iter().copied().chain(own).collect()
}

/// The detailed specimen's lines (ADR-1201 D4, D9): what a font covers,
/// line by line: printable ASCII; Latin letters with accents, and
/// punctuation; box drawing and block elements; common symbols and
/// arrows; Powerline's symbols; then Greek, Cyrillic, CJK and emoji. Each
/// line fits in 40 cells.
pub const DETAIL: [&str; 13] = [
    " !\"#$%&'()*+,-./0123456789:;<=>?",
    "@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_",
    "`abcdefghijklmnopqrstuvwxyz{|}~",
    "ÀÁÂÄÅÆÇÈÉÊËÍÎÏÑÓÔÖØÚÜÝß àáâäåæçèéêëíîïñ", // not on screen: a specimen line, drawn for its characters
    "óôöøúüýÿ ŁłŒœŠšŽžĞğİıŞş ¡¿«»“”‘’„–—…•", // not on screen: a specimen line, drawn for its characters
    "┌─┬─┐ ╔═╦═╗ ╭─╮ ┏━┳━┓ ░▒▓█ ▀▄▌▐ ▖▗▘▝",
    "├─┼─┤ ╠═╬═╣ ╰─╯ ┗━┻━┛ ■□▪▫ ▲▼◆◇○●",
    "€£¥¢§¶©®™°±×÷µ ←↑→↓↔↕⇐⇒ ✓✗★☆♠♣♥♦",
    "\u{e0a0} \u{e0a1} \u{e0a2} \u{e0b0} \u{e0b1} \u{e0b2} \u{e0b3} \u{e0b4} \u{e0b6}",
    "Αα Ββ Γγ Δδ Λλ Ξξ Ππ Σσ Φφ Ψψ Ωω", // not on screen: a specimen line, drawn for its characters
    "Аа Бб Вв Гг Дд Жж Ии Лл Фф Щщ Ыы Яя", // not on screen: a specimen line, drawn for its characters
    "日本語 中文 한국어 ひらがな カタカナ", // not on screen: a specimen line, drawn for its characters
    "😀 😂 👍 🎉 🚀 🌍 🔥 ✨ ❤",
];

/// The detailed specimen's line of superscripts and subscripts, drawn
/// after its other lines (ADR-1202 D14): each run of its text and the
/// script the run is drawn in, so the digits of x2 + y2 = z2 are
/// superscripts and the digits of H2O and CO2 are subscripts. Every
/// character of it is in printable ASCII, which [`DETAIL`] already holds,
/// so the line adds no character to the ones the preview counts. Its
/// superscripts and subscripts are all the digit 2, which one source
/// draws and makes small in one way, so the caption names one way
/// ([`Summary::script`]).
pub const SCRIPT_LINE: [(&str, Script); 10] = [
    ("x", Script::Baseline),
    ("2", Script::Super),
    (" + y", Script::Baseline),
    ("2", Script::Super),
    (" = z", Script::Baseline),
    ("2", Script::Super),
    ("   H", Script::Baseline),
    ("2", Script::Sub),
    ("O   CO", Script::Baseline), // not on screen: a specimen line, drawn for its characters
    ("2", Script::Sub),
];

/// [`SCRIPT_LINE`]'s characters, each with its script.
fn script_line() -> Vec<(char, Script)> {
    SCRIPT_LINE
        .iter()
        .flat_map(|&(run, script)| run.chars().map(move |c| (c, script)))
        .collect()
}

/// The characters [`SCRIPT_LINE`] draws in `script`, each once, in order.
fn script_characters(script: Script) -> Vec<char> {
    let mut seen = Vec::new();
    for (c, s) in script_line() {
        if s == script && !seen.contains(&c) {
            seen.push(c);
        }
    }
    seen
}

/// Where a character of a specimen is drawn from (ADR-1201 D4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    /// The frit's own sources.
    Font,
    /// The built-in font, which draws what the frit lacks.
    BuiltIn,
    /// Neither: the console draws nothing there.
    Missing,
}

/// The most pixels a picture takes, across and down: 3 MiB of RGBA, and
/// 4 MiB of kitty graphics' base64. A picture is cut to its area on the
/// screen first, and to this past it.
pub const PICTURE_MAX: (u32, u32) = (1024, 768);

/// How long the helper has to answer.
pub const HELPER_WAIT: Duration = Duration::from_secs(5);

/// The specimen's ink and paper.
const INK: [u8; 3] = [0xe8, 0xe8, 0xe8];
/// The ink of a character the built-in font draws in the detailed
/// specimen, and of the box that marks a missing one.
const MARK: [u8; 3] = [0x70, 0x70, 0x70];
const PAPER: [u8; 3] = [0x10, 0x10, 0x10];

/// A picture: its size in pixels and its pixels, RGBA, row by row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl Picture {
    /// Sets pixel (`x`, `y`) to `color`, where the picture has it.
    fn put(&mut self, x: u32, y: u32, color: [u8; 3]) {
        if x >= self.width || y >= self.height {
            return;
        }
        let at = usize::try_from(
            u64::from(y)
                .saturating_mul(u64::from(self.width))
                .saturating_add(u64::from(x))
                .saturating_mul(4),
        )
        .unwrap_or(usize::MAX);
        if let Some(px) = self.rgba.get_mut(at..at.saturating_add(3)) {
            px.copy_from_slice(&color);
        }
    }
}

/// How to start the glyph helper the console starts, `vtium-config serve`:
/// its program, and the options before `serve` that name where it finds
/// sources, as the command line named them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Helper {
    pub program: PathBuf,
    pub options: Vec<OsString>,
}

impl Helper {
    /// The helper at `program`, finding sources where the build says.
    pub fn at(program: impl Into<PathBuf>) -> Helper {
        Helper {
            program: program.into(),
            options: Vec::new(),
        }
    }
}

/// The pixel height `points` gives at `dpi` dots per inch, to the nearest
/// pixel: a point is 1/72 of an inch.
pub fn pixel_height(points: u32, dpi: u32) -> u32 {
    points.saturating_mul(dpi).saturating_add(36) / 72
}

/// One frame the helper sent.
type Frame = (u32, Vec<u8>);

/// One frame from the helper's output: its kind and its payload, at most
/// `FRAME_BYTES_MAX` bytes, or why the helper sent none.
pub(crate) fn frame(from: &mut dyn Read) -> Result<Frame, String> {
    let mut head = [0u8; 8];
    from.read_exact(&mut head)
        .map_err(|_| crate::words::HELPER_STOPPED.to_owned())?;
    let (kind, len) = head.split_at(4);
    let kind = u32::from_le_bytes(kind.try_into().unwrap_or_default());
    let len = u32::from_le_bytes(len.try_into().unwrap_or_default());
    if len > FRAME_BYTES_MAX {
        return Err(crate::words::HELPER_SENT_TOO_MUCH.to_owned());
    }
    let mut payload = vec![0u8; usize::try_from(len).unwrap_or(0)];
    from.read_exact(&mut payload)
        .map_err(|_| crate::words::HELPER_CUT_SHORT.to_owned())?;
    Ok((kind, payload))
}

fn pair(payload: &[u8]) -> Option<(u32, u32)> {
    let a = u32::from_le_bytes(payload.get(..4)?.try_into().ok()?);
    let b = u32::from_le_bytes(payload.get(4..8)?.try_into().ok()?);
    Some((a, b))
}

fn text(payload: &[u8]) -> String {
    String::from_utf8_lossy(payload).into_owned()
}

/// The characters of `lines`, each once, in order.
fn characters(lines: &[&str]) -> Vec<char> {
    let mut seen = Vec::new();
    for c in lines.iter().flat_map(|l| l.chars()) {
        if c != ' ' && !seen.contains(&c) {
            seen.push(c);
        }
    }
    seen
}

/// A request about `frit`, its glyphs, if it asks for any, normal ones.
fn request(kind: u32, frit: &FritText, cell: Cell, codepoints: Vec<u32>) -> ServeRequest {
    ServeRequest {
        cluster_width: Default::default(),
        kind,
        frit: frit.clone(),
        cell,
        band: vtium_font::spacing::Band::NONE,
        style: vtium_font::Style::default(),
        script: vtium_font::Script::Baseline,
        doubled: None,
        codepoints,
        clusters: Vec::new(),
        held: Vec::new(),
        console: None,
    }
}

fn send(stdin: &mut dyn Write, r: &ServeRequest) -> Result<(), String> {
    stdin
        .write_all(&r.encode())
        .and_then(|()| stdin.flush())
        .map_err(crate::words::helper_failed_to_write)
}

/// Sends `r`, as [`send`] does. A helper that fails as it starts sends its
/// failed frame and may close its end before the request is written, so
/// when the write fails, the helper's failed frame, read from `stdout`, is
/// the reason; the write's own error is the reason only when the helper
/// sent none.
fn send_or_failure(
    stdin: &mut dyn Write,
    stdout: &mut dyn Read,
    r: &ServeRequest,
) -> Result<(), String> {
    send(stdin, r).map_err(|why| failure_sent(stdout).unwrap_or(why))
}

/// The failure the helper sent before its frames end, if it sent one.
fn failure_sent(stdout: &mut dyn Read) -> Option<String> {
    loop {
        match frame(stdout) {
            Ok((FRAME_FAILED, payload)) => return Some(text(&payload)),
            Ok(_) => {}
            Err(_) => return None,
        }
    }
}

/// Starts `helper` under its own sandbox, with an empty environment, `/`
/// as its directory and its three pipes: this process opens every
/// descriptor close-on-exec, the TUI's copies of the terminal included, so
/// the process that parses fonts holds none of the user's terminal, and the
/// helper sheds any other descriptor it is given as it starts
/// ([`crate::serve::SHED_VAR`]).
pub(crate) fn start(helper: &Helper) -> Result<(Child, ChildStdin, ChildStdout), String> {
    start_as(helper, None)
}

/// [`start`], run as `account`, a uid and a gid, when one is given, as the
/// console runs the helper as `nobody` when it runs as root. std drops the
/// supplementary groups before it sets the uid, but goes on when the
/// kernel refuses that, so the helper's ids are read back from its
/// `/proc/<pid>/status` once it runs, and a helper that holds any id
/// besides `account`'s is ended and refused.
pub(crate) fn start_as(
    helper: &Helper,
    account: Option<(u32, u32)>,
) -> Result<(Child, ChildStdin, ChildStdout), String> {
    use std::os::unix::process::CommandExt;
    let mut command = Command::new(&helper.program);
    if let Some((uid, gid)) = account {
        command.uid(uid).gid(gid);
    }
    let mut child = command
        .args(&helper.options)
        .arg(crate::serve::SERVE_ARG)
        .env_clear()
        .current_dir("/")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| crate::words::cannot_start_helper(helper.program.display(), e))?;
    if let Some(account) = account {
        let held = std::fs::read_to_string(format!("/proc/{}/status", child.id()))
            .map_err(crate::words::helper_ids_unreadable)
            .and_then(|status| holds_account(&status, account));
        if let Err(why) = held {
            let _ = child.kill();
            let _ = child.wait();
            return Err(why);
        }
    }
    match (child.stdin.take(), child.stdout.take()) {
        (Some(i), Some(o)) => Ok((child, i, o)),
        _ => {
            let _ = child.kill();
            let _ = child.wait();
            Err(crate::words::HELPER_UNREACHABLE.to_owned())
        }
    }
}

/// Whether `status`, a helper's `/proc/<pid>/status`, shows it holding
/// `(uid, gid)` alone: each of its four uids `uid`, each of its four gids
/// `gid`, and no supplementary group. Says why not.
fn holds_account(status: &str, (uid, gid): (u32, u32)) -> Result<(), String> {
    let ids = |key: &str| -> Result<Vec<u32>, String> {
        let line = status
            .lines()
            .find_map(|l| l.strip_prefix(key))
            .ok_or_else(|| crate::words::helper_status_lacks(key))?;
        line.split_whitespace()
            .map(|id| {
                id.parse()
                    .map_err(|_| crate::words::helper_status_unreadable(key))
            })
            .collect()
    };
    let (uids, gids, groups) = (ids("Uid:")?, ids("Gid:")?, ids("Groups:")?);
    if uids.len() != 4 || uids.iter().any(|&u| u != uid) {
        return Err(crate::words::helper_uids(&uids, uid));
    }
    if gids.len() != 4 || gids.iter().any(|&g| g != gid) {
        return Err(crate::words::helper_gids(&gids, gid));
    }
    if !groups.is_empty() {
        return Err(crate::words::helper_groups(&groups, uid));
    }
    Ok(())
}

/// Starts `helper` under its own sandbox, runs `talk` on its pipes, and
/// ends it; `talk`'s answer, or why there is none, within
/// [`HELPER_WAIT`].
fn with_helper<T: Send + 'static>(
    helper: &Helper,
    talk: impl FnOnce(&mut dyn Write, &mut dyn Read) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let (mut child, mut stdin, mut stdout) = start(helper)?;
    let (done, answer) = mpsc::channel();
    std::thread::spawn(move || {
        let result = talk(&mut stdin, &mut stdout);
        drop(stdin);
        let _ = done.send(result);
    });
    let result = answer
        .recv_timeout(HELPER_WAIT)
        .unwrap_or_else(|_| Err(crate::words::HELPER_TOO_SLOW.to_owned()));
    let _ = child.kill();
    let _ = child.wait();
    result
}

/// What the helper said of one frit's sources.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sources {
    /// The helper read the frit: the sources it left out, which this
    /// machine lacks or refuses, none when it has them all.
    LeftOut(Vec<LeftOut>),
    /// The helper read the frit and found no source of it it can draw from,
    /// or the frit cannot be read: why, and the sources it left out, which
    /// are none when the frit cannot be read.
    DrawsNothing(String, Vec<LeftOut>),
    /// No answer came for the frit: the helper did not start, failed, or
    /// stalled before it answered; why. Nothing is known of its sources.
    Unknown(String),
}

/// The sources each of `frits` lacks or refuses, asked of one helper at
/// `helper` over one pipe, since the helper reads each frit once and
/// answers each sources query at once. Each answer is waited for at most
/// [`HELPER_WAIT`]; the answers that came are kept, and once one does not
/// come, the helper fails, ends, or cannot be started, every frit still
/// unanswered is [`Sources::Unknown`], with why. A failed frame is the
/// helper's own failure, as when it fails as it starts, and never a frit's
/// answer: a frit the helper draws nothing from has a frame of its own. A
/// warning is skipped, and a frame of any other kind is the helper's
/// failure too.
pub fn sources_of(helper: &Helper, frits: Vec<FritText>) -> Vec<Sources> {
    sources_through(helper, None, frits)
}

/// [`sources_of`], with the helper reading the font files through
/// `active`, the active fonts that the console names to its own helpers,
/// where it is given. A font file that `active` does not list is then left
/// out as the console leaves it out: missing, with the path and why.
///
/// References:
/// - ADR-1205 D4: vtium draws only from the active fonts, and the console
///   names them to each font helper.
pub fn sources_through(
    helper: &Helper,
    active: Option<&crate::serve::ActiveAsk>,
    frits: Vec<FritText>,
) -> Vec<Sources> {
    found_through(helper, active, frits)
        .into_iter()
        .map(|found| found.sources)
        .collect()
}

/// What the helper said of one frit's sources, with what it found of each
/// font the frit needs ([`found_of`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// Whether the frit draws, and from which sources.
    pub sources: Sources,
    /// Every source the helper left out, which this machine lacks or
    /// refuses, also when the frit has no source left and draws nothing.
    pub left_out: Vec<LeftOut>,
    /// The fonts that differ from what their sources need.
    pub differs: Vec<Differs>,
}

/// What the helper said of each of `frits`, as [`sources_of`] asks it, with
/// every source left out, also of a frit that draws nothing because no
/// source of it is on this machine, and the fonts that differ from what
/// their sources need: a font that lacks a character its `check=` names,
/// which is also among the sources left out, a font of a lower version than
/// its `version=`, and a file whose SHA-256 is not its `sha256=`.
///
/// Each frit is asked of a helper of its own, under a wait of its own. A
/// helper keeps the fonts of every frit it has read until it exits, under
/// its memory limit, so one helper that read the whole catalog ran out of
/// memory and aborted, and the frits after that point got no answer. Once
/// a helper gives no answer, the frits not yet asked are unknown for the
/// same reason, so a helper that never answers costs one wait, not one for
/// each frit.
///
/// References:
/// - ADR-1204 D7: what vtium-config reports of each font a set needs,
///   whether or not the set has a font left.
pub fn found_of(helper: &Helper, frits: Vec<FritText>) -> Vec<Found> {
    found_through(helper, None, frits)
}

/// [`found_of`], through the active fonts `active` where it is given, as
/// [`sources_through`] says.
fn found_through(
    helper: &Helper,
    active: Option<&crate::serve::ActiveAsk>,
    frits: Vec<FritText>,
) -> Vec<Found> {
    let mut answers: Vec<Found> = Vec::with_capacity(frits.len());
    for frit in frits {
        let unanswered = answers.last().and_then(|last| match &last.sources {
            Sources::Unknown(why) => Some(why.clone()),
            _ => None,
        });
        match unanswered {
            Some(why) => answers.push(Found {
                sources: Sources::Unknown(why),
                left_out: Vec::new(),
                differs: Vec::new(),
            }),
            None => answers.extend(found_in_one(helper, active, vec![frit])),
        }
    }
    answers
}

/// What one helper said of each of `frits`, every request written before
/// the answers are read, under one wait ([`found_of`]).
fn found_in_one(
    helper: &Helper,
    active: Option<&crate::serve::ActiveAsk>,
    frits: Vec<FritText>,
) -> Vec<Found> {
    let count = frits.len();
    let mut answers = Vec::with_capacity(count);
    let active = active.map(crate::serve::ActiveAsk::encode);
    let session = start(helper).map(|(child, mut stdin, mut stdout)| {
        let (arrived, answer) = mpsc::channel();
        std::thread::spawn(move || {
            let empty = Cell {
                width: 0,
                height: 0,
            };
            // A helper that fails as it starts sends its failed frame and
            // may close its end before every request is written. The
            // answers it sent are still read, and its failed frame is the
            // reason; the write's own error is the reason only when the
            // helper sent none.
            let mut unsent = None;
            // the active fonts go first, as the console sends them first
            if let Some(bytes) = &active
                && let Err(e) = stdin.write_all(bytes).and_then(|()| stdin.flush())
            {
                unsent = Some(crate::words::helper_failed_to_write(e));
            }
            for frit in frits.iter().filter(|_| unsent.is_none()) {
                if let Err(why) = send(&mut stdin, &request(SOURCES, frit, empty, Vec::new())) {
                    unsent = Some(why);
                    break;
                }
            }
            for _ in 0..frits.len() {
                let found = loop {
                    match frame(&mut stdout) {
                        Ok((FRAME_SOURCES, payload)) => {
                            let answer = text(&payload);
                            let left_out: Vec<LeftOut> =
                                answer.lines().filter_map(LeftOut::parse).collect();
                            // a frit with no source left says so in a line
                            // of its own, before the sources it lacks
                            let sources = match DrawsNothing::parse(&answer) {
                                Some(why) => Sources::DrawsNothing(why, left_out.clone()),
                                None => Sources::LeftOut(left_out.clone()),
                            };
                            break Ok(Found {
                                sources,
                                left_out,
                                differs: answer.lines().filter_map(Differs::parse).collect(),
                            });
                        }
                        Ok((FRAME_DRAWS_NOTHING, payload)) => {
                            break Ok(Found {
                                sources: Sources::DrawsNothing(text(&payload), Vec::new()),
                                left_out: Vec::new(),
                                differs: Vec::new(),
                            });
                        }
                        Ok((FRAME_FAILED, payload)) => {
                            break Err(crate::words::helper_failed(text(&payload)));
                        }
                        // a warning a frit's text gave comes before its
                        // answer, and the sandbox's report before the
                        // first; any other kind answers no sources query,
                        // and taking the next frame as this frit's answer
                        // would give each later frit the one before's
                        Ok((FRAME_WARNING | FRAME_SANDBOX, _)) => {}
                        Ok(_) => {
                            break Err(crate::words::HELPER_UNEXPECTED.to_owned());
                        }
                        Err(why) => break Err(unsent.clone().unwrap_or(why)),
                    }
                };
                let failed = found.is_err();
                if arrived.send(found).is_err() || failed {
                    return;
                }
            }
        });
        (child, answer)
    });
    let why = match session {
        Ok((mut child, answer)) => {
            let why = loop {
                if answers.len() >= count {
                    break String::new();
                }
                match answer.recv_timeout(HELPER_WAIT) {
                    Ok(Ok(found)) => answers.push(found),
                    Ok(Err(why)) => break why,
                    Err(mpsc::RecvTimeoutError::Timeout) => {
                        break crate::words::HELPER_TOO_SLOW.to_owned();
                    }
                    Err(mpsc::RecvTimeoutError::Disconnected) => {
                        break crate::words::HELPER_STOPPED.to_owned();
                    }
                }
            };
            let _ = child.kill();
            let _ = child.wait();
            why
        }
        Err(why) => why,
    };
    while answers.len() < count {
        answers.push(Found {
            sources: Sources::Unknown(why.clone()),
            left_out: Vec::new(),
            differs: Vec::new(),
        });
    }
    answers
}

/// A frit's specimen as the helper drew it at one height: the glyphs it
/// sent at the frit's cell there, and what they are drawn with.
pub struct Sample {
    /// The specimen's lines.
    pub lines: Vec<&'static str>,
    /// The frit's cell at the height asked.
    pub cell: Cell,
    /// The height the faces are drawn at.
    face_height: u32,
    /// The frit's glyphs, each set the helper sent.
    sets: Vec<Arc<Set>>,
    /// Whether the detailed picture draws [`SCRIPT_LINE`] after `lines`.
    script_line: bool,
    /// The superscript and subscript glyphs of [`SCRIPT_LINE`]'s
    /// characters, each set the helper sent with its script.
    scripts: Vec<(Script, Arc<Set>)>,
    /// How the helper made each of those glyphs (ADR-1202 D14), by its
    /// script and its codepoint.
    made: Vec<(Script, u32, Made)>,
    /// The locale, which chooses the built-in font that draws what the
    /// frit lacks, as the console chooses it.
    locale: String,
}

/// What a size gives, for a terminal that draws no pictures (ADR-1201 D4):
/// the cell, the grid it gives on a display, how many of the specimen's
/// characters the frit draws itself, and how it makes its superscripts and
/// subscripts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Summary {
    pub cell: Cell,
    /// The columns and rows the cell gives on the display measured, where
    /// one was.
    pub grid: Option<(u32, u32)>,
    pub covered: usize,
    pub of: usize,
    /// How the helper made the superscripts and subscripts of
    /// [`SCRIPT_LINE`] (ADR-1202 D14), the way of the first that the frit
    /// draws itself: none when the frit draws none of them.
    pub script: Option<Made>,
}

/// Asks the helper on `stdin` and `stdout` for `frit`'s cell at `height`
/// pixels: the cell, and the height its faces are drawn at, which is the
/// cell's height for an outline frit.
fn ask_cell(
    stdin: &mut dyn Write,
    stdout: &mut dyn Read,
    frit: &FritText,
    height: u32,
) -> Result<(Cell, u32), String> {
    send_or_failure(
        stdin,
        stdout,
        &request(OWN_CELL, frit, Cell { width: 0, height }, Vec::new()),
    )?;
    loop {
        let (kind, payload) = frame(stdout)?;
        let pair = || pair(&payload).ok_or(crate::words::HELPER_CUT_SHORT);
        match kind {
            FRAME_OWN_CELL => {
                let (w, h) = pair()?;
                return Ok((
                    Cell {
                        width: w,
                        height: h,
                    },
                    height,
                ));
            }
            FRAME_OUTLINE_CELL => {
                let (w, h) = pair()?;
                return Ok((
                    Cell {
                        width: w,
                        height: h,
                    },
                    h,
                ));
            }
            FRAME_NO_OWN_CELL => {
                let cell = Cell {
                    width: (height / 2).max(1),
                    height,
                };
                return Ok((cell, height));
            }
            FRAME_FAILED => return Err(text(&payload)),
            _ => {}
        }
    }
}

/// What the helper answers an ask with: each set it sends, and the
/// codepoints and ways its made frame names.
type Answer = (Vec<Arc<Set>>, Vec<(u32, Made)>);

/// Asks the helper on `stdin` and `stdout` for the glyphs of `codepoints`
/// in `frit` at `cell`: each set it sends.
fn ask_glyphs(
    stdin: &mut dyn Write,
    stdout: &mut dyn Read,
    frit: &FritText,
    cell: Cell,
    codepoints: Vec<u32>,
) -> Result<Vec<Arc<Set>>, String> {
    let ask = request(ASK, frit, cell, codepoints);
    ask_sets(stdin, stdout, &ask).map(|(sets, _)| sets)
}

/// Asks the helper on `stdin` and `stdout` for the glyphs of `codepoints`
/// in `frit` at `cell` in `script`, a superscript or subscript, and how it
/// made each (ADR-1202 D14): each set it sends, and the codepoints and ways
/// its made frame names.
fn ask_made(
    stdin: &mut dyn Write,
    stdout: &mut dyn Read,
    frit: &FritText,
    (cell, script): (Cell, Script),
    codepoints: Vec<u32>,
) -> Result<Answer, String> {
    let ask = ServeRequest {
        cluster_width: Default::default(),
        script,
        ..request(ASK_MADE, frit, cell, codepoints)
    };
    ask_sets(stdin, stdout, &ask)
}

/// Sends the ask `ask` on `stdin` and reads its answer from `stdout` to its
/// done frame: each set it sends, and the codepoints and ways its made
/// frame names, none for an ask that is no [`ASK_MADE`].
fn ask_sets(
    stdin: &mut dyn Write,
    stdout: &mut dyn Read,
    ask: &ServeRequest,
) -> Result<Answer, String> {
    send_or_failure(stdin, stdout, ask)?;
    let (mut sets, mut made) = (Vec::new(), Vec::new());
    loop {
        let (kind, payload) = frame(stdout)?;
        match kind {
            FRAME_GLYPHS => {
                // the rows line spacing adds, none here, then the set
                let set = payload.get(8..).ok_or(crate::words::GLYPHS_WITHOUT_BAND)?;
                let set = Set::from_bytes(set.to_vec()).map_err(|e| format!("{e:?}"))?;
                sets.push(Arc::new(set));
            }
            FRAME_MADE => {
                made = Made::decode_all(&payload).ok_or(crate::words::HELPER_MADE_UNREADABLE)?;
            }
            FRAME_DONE => return Ok((sets, made)),
            FRAME_FAILED => return Err(text(&payload)),
            _ => {}
        }
    }
}

/// The warnings the helper at `helper` sends as it answers a sources
/// query about `frit`: the warnings of its text and of its sources, and the
/// notes on its `script-source=` lines (ADR-1202 D12), each naming the
/// frit by its name and the line.
pub fn warnings_of(helper: &Helper, frit: &FritText) -> Result<Vec<String>, String> {
    let frit = frit.clone();
    let empty = Cell {
        width: 0,
        height: 0,
    };
    with_helper(helper, move |stdin, stdout| {
        send_or_failure(stdin, stdout, &request(SOURCES, &frit, empty, Vec::new()))?;
        let mut warnings = Vec::new();
        loop {
            match frame(stdout)? {
                (FRAME_WARNING, payload) => warnings.push(text(&payload)),
                // the sandbox's report, before the helper's first answer
                (FRAME_SANDBOX, _) => {}
                (FRAME_SOURCES | FRAME_DRAWS_NOTHING, _) => return Ok(warnings),
                (FRAME_FAILED, payload) => {
                    return Err(crate::words::helper_failed(text(&payload)));
                }
                _ => return Err(crate::words::HELPER_UNEXPECTED.to_owned()),
            }
        }
    })
}

/// `frit`'s cell at `height` pixels, as the helper at `helper` gives it,
/// and the height its faces are drawn at.
pub fn own_cell(helper: &Helper, frit: &FritText, height: u32) -> Result<(Cell, u32), String> {
    let frit = frit.clone();
    with_helper(helper, move |stdin, stdout| {
        ask_cell(stdin, stdout, &frit, height)
    })
}

/// Asks the helper at `helper` for `frit`'s cell at `height` pixels and
/// then for the glyphs of `locale`'s specimen at that cell.
pub fn sample(
    helper: &Helper,
    frit: &FritText,
    height: u32,
    locale: &str,
) -> Result<Sample, String> {
    sample_of(helper, frit, height, locale, (lines(locale), false))
}

/// The detailed specimen of `frit` at `height` pixels, [`DETAIL`] and the
/// locale's line where it has one, then [`SCRIPT_LINE`], as the helper at
/// `helper` draws it: what the TUI's Fonts view and `preview` show of what
/// a font covers (ADR-1201 D4, D9), and of its superscripts and subscripts
/// (ADR-1202 D14).
pub fn detail(
    helper: &Helper,
    frit: &FritText,
    height: u32,
    locale: &str,
) -> Result<Sample, String> {
    sample_of(helper, frit, height, locale, (detail_lines(locale), true))
}

/// The detailed specimen's lines of text for `locale`: [`DETAIL`], then
/// the locale's line where it has one. [`SCRIPT_LINE`] follows them in
/// the specimen. The picture of the detailed specimen and the Fonts
/// view's preview in a vtium console both take their lines from here
/// (ADR-1201 D4).
pub fn detail_lines(locale: &str) -> Vec<&'static str> {
    let own = lines(locale).into_iter().skip(LINES.len());
    DETAIL.into_iter().chain(own).collect()
}

/// `lines` of `frit` at `height` pixels, as the helper at `helper` draws
/// them, [`SCRIPT_LINE`] after them where `script_line` says: its cell,
/// then the glyphs of the lines' characters at that cell, then the
/// superscript and subscript glyphs of [`SCRIPT_LINE`]'s characters and how
/// the helper made each, which the summary names (ADR-1202 D14).
fn sample_of(
    helper: &Helper,
    frit: &FritText,
    height: u32,
    locale: &str,
    (lines, script_line): (Vec<&'static str>, bool),
) -> Result<Sample, String> {
    let codepoints: Vec<u32> = characters(&lines).into_iter().map(u32::from).collect();
    let frit = frit.clone();
    let (sets, scripts, made, cell, face_height) = with_helper(helper, move |stdin, stdout| {
        let (cell, face_height) = ask_cell(stdin, stdout, &frit, height)?;
        let sets = ask_glyphs(stdin, stdout, &frit, cell, codepoints)?;
        // the console asks for a script glyph at the cell it draws, a
        // bitmap frit's own cell at the whole multiple the faces draw it
        // at, where a smaller multiple can give it (ADR-1202 D3)
        let drawn = drawn_cell(cell, face_height);
        let (mut scripts, mut made) = (Vec::new(), Vec::new());
        for script in [Script::Super, Script::Sub] {
            let want = script_characters(script)
                .into_iter()
                .map(u32::from)
                .collect();
            let (sets, how) = ask_made(stdin, stdout, &frit, (drawn, script), want)?;
            scripts.extend(sets.into_iter().map(|set| (script, set)));
            made.extend(how.into_iter().map(|(c, how)| (script, c, how)));
        }
        Ok((sets, scripts, made, cell, face_height))
    })?;
    Ok(Sample {
        lines,
        cell,
        face_height,
        sets,
        script_line,
        scripts,
        made,
        locale: locale.to_owned(),
    })
}

/// The cell that `cell` is drawn at by a face of `height` pixels: `cell`
/// at the whole multiple [`SetFace::new`] scales it by, the largest whose
/// height is not over `height`, at least 1 and with no side past
/// [`vtium_font::CELL_SIDE_MAX`]. The helper's cell answer for a bitmap
/// font set is the font's own cell and the height asked for, so this is
/// the cell the console draws that set in at that height.
pub fn drawn_cell(cell: Cell, height: u32) -> Cell {
    let fit = vtium_font::CELL_SIDE_MAX
        .checked_div(cell.width.max(cell.height))
        .unwrap_or(1);
    let k = height
        .checked_div(cell.height)
        .unwrap_or(1)
        .clamp(1, fit.max(1));
    Cell {
        width: cell.width.saturating_mul(k),
        height: cell.height.saturating_mul(k),
    }
}

/// A picture of the console with a change applied (ADR-1201 D4): the TUI's
/// screen laid out at the grid the change gives on the display, drawn in
/// the change's font at its cell, one pixel of the console to one pixel of
/// the picture, as many whole character cells of its content as `max`
/// holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shot {
    /// The font, a frit's name or a built-in font's.
    pub font: String,
    /// The pixel height the font is asked for.
    pub height: u32,
    /// The font's cell at that height, and the height its faces draw at.
    pub cell: Cell,
    pub face_height: u32,
    /// The display's size in pixels.
    pub display: (u32, u32),
    /// The columns and rows `cell` gives on `display`.
    pub grid: (usize, usize),
    /// The TUI's screen at `grid`.
    pub screen: Vec<vtium_config_widgets::canvas::Row>,
    /// The palette the draft's `palette` key names, and whether the TUI
    /// draws color at all.
    pub palette: String,
    pub color: bool,
    /// The most pixels the picture takes, across and down: the preview
    /// area.
    pub max: (u32, u32),
    /// The effect the picture is drawn through, which the Effects tab
    /// previews, or none.
    pub filter: Option<Filtered>,
}

/// An effect that a picture of the console is drawn through.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Filter {
    /// The vtlook `name`, read from its file `file`.
    Vtlook { name: String, file: PathBuf },
    /// The color map in the `.cube` file at this path.
    Cube(PathBuf),
}

/// An effect with the color maps the draft holds active, which are the
/// only `.cube` files the picture may read, as the console reads only the
/// files its batch lists.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Filtered {
    pub filter: Filter,
    pub active: Vec<PathBuf>,
}

/// What became of the effect that a picture was drawn through.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The picture shows the effect.
    Applied,
    /// The picture shows the effect's color filters, and leaves out its
    /// spatial filters, which only the GPU path draws.
    ColorOnly,
    /// vtium cannot build the effect's color table, for this reason, so
    /// the picture shows the console without it.
    Failed(String),
}

/// Draws `picture` through `filtered`, as the console draws its screen
/// through a vtlook's color table on the CPU path. The vtlook is read
/// under `trust`. Its `.cube` files, and a color map's own file, are read
/// from `looks` through the gate every resource passes: the batch of the
/// draft's active color maps, and `rule`. When vtium cannot build the
/// table, the picture stays as it is and the outcome says why.
///
/// A color map alone is read as a vtlook of one `cube` filter, so both
/// kinds of effect take the console's own path from file to table.
///
/// References:
/// - ADR-1205 D8: the Effects tab previews an effect as a picture of the console with the effect applied, and leaves the live console alone.
/// - ADR-1205 D4: a `.cube` file that the batch does not list, or that fails the trust rule, counts as missing.
/// - ADR-1304 D2, D3: one color table for every color filter, and the CPU path draws the color layer and skips the spatial one.
pub fn through(
    picture: &mut Picture,
    filtered: &Filtered,
    looks: &std::path::Path,
    trust: &vtium_settings::Trust,
    rule: vtium_settings::cullet::Rule,
) -> Outcome {
    use vtium_settings::batch::{Batch, Entry};
    use vtium_settings::vtlook;
    let gate = vtium_settings::cullet::Gate::new(
        rule,
        None,
        Batch::new(
            filtered
                .active
                .iter()
                .map(|p| Entry::Path(p.clone()))
                .collect(),
        ),
    );
    // the first error with its file and line, as `vtium check-config`
    // prints it
    let first = |failure: vtlook::Failure| {
        Outcome::Failed(
            failure
                .reports
                .first()
                .map_or_else(String::new, |r| format!("{}: {r}", r.at())),
        )
    };
    let (look, dir) = match &filtered.filter {
        Filter::Vtlook { name, file } => {
            let read = file.parent().map(|dir| vtlook::read(name, dir, trust));
            match read {
                Some(Ok(look)) => (look, looks.to_path_buf()),
                Some(Err(failure)) => return first(failure),
                None => return Outcome::Failed(file.display().to_string()),
            }
        }
        Filter::Cube(path) => {
            let (Some(dir), Some(name)) = (path.parent(), path.file_name()) else {
                return Outcome::Failed(path.display().to_string());
            };
            let text = format!(
                "version = 1\n[color cube]\nfile = {}\n", // not on screen: a vtlook file's text
                name.to_string_lossy()
            );
            match vtlook::read_text(crate::words::COLOR_MAP, path, text.as_bytes()) {
                Ok(look) => (look, dir.to_path_buf()),
                Err(failure) => return first(failure),
            }
        }
    };
    drawn_through(picture, &look, &dir, &gate)
}

/// Draws `picture` through the vtlook `look`, which reads cleanly, as the
/// CPU path draws a frame: its color filters merged into one color table,
/// each `.cube` file read from `dir` through `gate`. The CPU path draws no
/// spatial filter, so a vtlook that holds any is shown in its colors
/// alone, and the outcome says so.
fn drawn_through(
    picture: &mut Picture,
    look: &vtium_settings::vtlook::Vtlook,
    dir: &std::path::Path,
    gate: &vtium_settings::cullet::Gate,
) -> Outcome {
    use vtium_settings::vtlook;
    if !look.color.is_empty() {
        let cubes = vtlook::Cubes { dir, gate };
        let table = match vtlook::table_with(look, &cubes) {
            Ok(table) => table,
            Err(failure) => {
                return Outcome::Failed(
                    failure
                        .reports
                        .first()
                        .map_or_else(String::new, |r| format!("{}: {r}", r.at())),
                );
            }
        };
        if let Err(e) = map_pixels(picture, &table) {
            return Outcome::Failed(e.to_string());
        }
    }
    if look.spatial.is_empty() {
        Outcome::Applied
    } else {
        Outcome::ColorOnly
    }
}

/// Maps each pixel of `picture` through `table`, keeping its alpha.
fn map_pixels(
    picture: &mut Picture,
    table: &vtium_render::filter::Table,
) -> Result<(), std::collections::TryReserveError> {
    let mut lookup = vtium_render::filter::Lookup::new(table)?;
    for [r, g, b, _] in picture.rgba.as_chunks_mut::<4>().0 {
        let from = u32::from(*r) << 16 | u32::from(*g) << 8 | u32::from(*b);
        let [_, nr, ng, nb] = lookup.map(from).to_be_bytes();
        (*r, *g, *b) = (nr, ng, nb);
    }
    Ok(())
}

/// The size of the picture of `shot`, as the detailed specimen is sized:
/// whole character cells of the screen's content, from its top left, as
/// many columns and rows as the shot's `max` holds and at most
/// [`PICTURE_MAX`] (see `whole_cells`). Each glyph keeps its own pixel
/// size, so a bigger cell gives a bigger picture.
pub fn shown(shot: &Shot) -> Result<(u32, u32), String> {
    let (cell, (dw, dh)) = (shot.cell, shot.display);
    if cell.width == 0 || cell.height == 0 || dw == 0 || dh == 0 {
        return Err(crate::words::TOO_LARGE_FOR_PREVIEW.to_owned());
    }
    whole_cells(cell, content(shot), shot.max)
}

/// The columns and rows of `shot`'s screen that hold something to see:
/// to the last character that is not a blank, or that has a background of
/// its own, on any row, and to the last row with one; at least one of
/// each, and at most the grid.
fn content(shot: &Shot) -> (u32, u32) {
    let (mut cols, mut rows) = (0usize, 0usize);
    for (row, line) in shot.screen.iter().take(shot.grid.1).enumerate() {
        let mut col = 0usize;
        for span in line {
            let filled = span.style.bg.is_some() || span.style.reverse;
            for c in shown_text(span).chars() {
                col = col.saturating_add(
                    vtium_config_widgets::canvas::width(&c.to_string()).clamp(1, 2),
                );
                if filled || (c != ' ' && !c.is_control()) {
                    cols = cols.max(col);
                    rows = row.saturating_add(1);
                }
            }
        }
    }
    let side = |n: usize, most: usize| u32::try_from(n.clamp(1, most.max(1))).unwrap_or(u32::MAX);
    (side(cols, shot.grid.0), side(rows, shot.grid.1))
}

/// The size of a picture of `content` columns and rows of `cell`, the
/// detailed specimen's and the picture of the console's alike: as many
/// whole columns and rows of it as `max` holds, and at most
/// [`PICTURE_MAX`], one pixel of the console to one pixel of the picture.
/// There is no picture where not one character cell fits.
fn whole_cells(cell: Cell, content: (u32, u32), max: (u32, u32)) -> Result<(u32, u32), String> {
    let room = |side: u32, most: u32, of: u32| side.min(most).checked_div(of).unwrap_or(0);
    let cols = content.0.min(room(max.0, PICTURE_MAX.0, cell.width));
    let rows = content.1.min(room(max.1, PICTURE_MAX.1, cell.height));
    if cols == 0 || rows == 0 {
        return Err(crate::words::NO_LINE_FITS.to_owned());
    }
    Ok((
        cols.saturating_mul(cell.width),
        rows.saturating_mul(cell.height),
    ))
}

/// The picture `shot` asks for, its glyphs drawn by the helper at
/// `helper` in `locale`.
pub fn screen(
    helper: &Helper,
    frit: &FritText,
    shot: &Shot,
    locale: &str,
) -> Result<Picture, String> {
    let mut chars: Vec<char> = Vec::new();
    for row in &shot.screen {
        for span in row {
            for c in shown_text(span).chars() {
                if c != ' ' && !c.is_control() && !chars.contains(&c) {
                    chars.push(c);
                }
            }
        }
    }
    let codepoints: Vec<u32> = chars.into_iter().map(u32::from).collect();
    let frit = frit.clone();
    let cell = shot.cell;
    let sets = with_helper(helper, move |stdin, stdout| {
        ask_glyphs(stdin, stdout, &frit, cell, codepoints)
    })?;
    let sample = Sample {
        lines: Vec::new(),
        cell,
        face_height: shot.face_height,
        sets,
        script_line: false,
        scripts: Vec::new(),
        made: Vec::new(),
        locale: locale.to_owned(),
    };
    sample.screen(shot)
}

/// A span's text as the screen shows it: a raw span without its escapes.
fn shown_text(span: &vtium_config_widgets::canvas::Span) -> String {
    if !span.raw {
        return span.text.clone();
    }
    let mut out = String::new();
    let mut chars = span.text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' && chars.peek() == Some(&'[') {
            chars.next();
            for c in chars.by_ref() {
                if ('@'..='~').contains(&c) {
                    break;
                }
            }
            continue;
        }
        out.push(c);
    }
    out
}

/// The specimen of `frit` at `height` pixels in `locale`, drawn by the
/// helper at `helper`, as many whole lines and columns of it as fit in
/// `max` pixels across and down, and at most [`PICTURE_MAX`].
pub fn draw(
    helper: &Helper,
    frit: &FritText,
    height: u32,
    max: (u32, u32),
    locale: &str,
) -> Result<Picture, String> {
    let max = (max.0.min(PICTURE_MAX.0), max.1.min(PICTURE_MAX.1));
    if height > max.1 || height == 0 {
        return Err(crate::words::TOO_LARGE_FOR_PREVIEW.to_owned());
    }
    sample(helper, frit, height, locale)?.picture(max)
}

impl Sample {
    /// The faces the specimen is drawn with: the frit's, then the built-in
    /// font, which draws every character the frit does not give, as the
    /// console draws it (ADR-1200 D7).
    fn faces(&self) -> Vec<SetFace> {
        let mut faces = self.frit_faces();
        let cell_height = faces.first().map_or(self.face_height, |f| f.cell().height);
        if let Some(face) = builtin(builtin_name(cell_height, &self.locale))
            .and_then(|set| SetFace::new(set, self.face_height))
        {
            faces.push(face);
        }
        faces
    }

    /// Where each character of the specimen is drawn from, each once, in
    /// order: the frit, the built-in font, or neither.
    pub fn origins(&self) -> Vec<(char, Origin)> {
        let faces = self.faces();
        let own = self.frit_faces().len();
        characters(&self.lines)
            .into_iter()
            .map(|c| (c, origin(&faces, own, c)))
            .collect()
    }

    /// The specimen as a picture that shows which characters the font has: a
    /// character the frit draws in the ink, one the built-in font draws in
    /// grey, and one neither draws as an empty grey box, so a gap shows
    /// (ADR-1201 D4).
    /// The detailed specimen ends with [`SCRIPT_LINE`], its superscripts
    /// and subscripts the glyphs the helper made for them (ADR-1202 D14).
    pub fn detailed(&self, max: (u32, u32)) -> Result<Picture, String> {
        let max = (max.0.min(PICTURE_MAX.0), max.1.min(PICTURE_MAX.1));
        let mut lines = plain(&self.lines);
        if self.script_line {
            lines.push(script_line());
        }
        let own = self.frit_faces().len();
        lay_out(
            &self.faces(),
            (own, true),
            &lines,
            &self.script_faces(),
            max,
        )
    }

    /// The faces of the frit's own superscript and subscript glyphs, each
    /// with its script.
    fn script_faces(&self) -> Vec<(Script, SetFace)> {
        self.scripts
            .iter()
            .filter_map(|(script, s)| {
                Some((*script, SetFace::new(Arc::clone(s), self.face_height)?))
            })
            .collect()
    }

    /// The faces of the frit's own glyphs.
    fn frit_faces(&self) -> Vec<SetFace> {
        self.sets
            .iter()
            .filter_map(|s| SetFace::new(Arc::clone(s), self.face_height))
            .collect()
    }

    /// The specimen as a picture, as many whole lines and columns of it as
    /// fit in `max` pixels, and at most [`PICTURE_MAX`].
    pub fn picture(&self, max: (u32, u32)) -> Result<Picture, String> {
        let max = (max.0.min(PICTURE_MAX.0), max.1.min(PICTURE_MAX.1));
        let own = self.frit_faces().len();
        lay_out(&self.faces(), (own, false), &plain(&self.lines), &[], max)
    }

    /// The picture `shot` asks for: its screen laid out cell by cell in its
    /// cell on its display, each cell in its colors from the palette the
    /// shot names, the rest of the display in the palette's background.
    /// One pixel of the console is one pixel of the picture, and the
    /// picture is as many whole character cells of the screen's content,
    /// from its top left, as the shot's `max` holds: the sizing of the
    /// detailed specimen, [`shown`] (ADR-1201 D4).
    pub fn screen(&self, shot: &Shot) -> Result<Picture, String> {
        let (width, height) = shown(shot)?;
        let faces = self.faces();
        let cell = shot.cell;
        let palette = vtium_term::Palette::named(&shot.palette).unwrap_or_default();
        let rgb = |c: vtium_term::Rgb| [c.r, c.g, c.b];
        // the grid's last column and row, and the display past them, are
        // the background, as is a cell the screen has no text for
        let paper = rgb(palette.bg());
        let mut picture = Picture {
            width,
            height,
            rgba: std::iter::repeat_n([paper[0], paper[1], paper[2], 255], {
                usize::try_from(u64::from(width).saturating_mul(u64::from(height))).unwrap_or(0)
            })
            .flatten()
            .collect(),
        };
        let (grid_w, grid_h) = (
            u32::try_from(shot.grid.0)
                .unwrap_or(0)
                .saturating_mul(cell.width)
                .min(width),
            u32::try_from(shot.grid.1)
                .unwrap_or(0)
                .saturating_mul(cell.height)
                .min(height),
        );
        let mut drawn: std::collections::BTreeMap<char, Option<vtium_font::Glyph>> =
            std::collections::BTreeMap::new();
        for (row, line) in shot.screen.iter().take(shot.grid.1).enumerate() {
            let top = u32::try_from(row)
                .unwrap_or(u32::MAX)
                .saturating_mul(cell.height);
            if top >= grid_h {
                break;
            }
            let mut col = 0usize;
            let mut cells: Vec<(char, [u8; 3], [u8; 3], usize)> = Vec::new();
            for span in line {
                let style = span.style;
                let pick = |c: Option<vtium_config_widgets::color::Color>,
                            default: vtium_term::Rgb| match c {
                    Some(c) if shot.color => rgb(palette.color(c.index())),
                    _ => rgb(default),
                };
                let (mut ink, mut back) =
                    (pick(style.fg, palette.fg()), pick(style.bg, palette.bg()));
                if style.reverse {
                    std::mem::swap(&mut ink, &mut back);
                }
                for c in shown_text(span).chars() {
                    let wide = vtium_config_widgets::canvas::width(&c.to_string()).clamp(1, 2);
                    cells.push((c, ink, back, wide));
                }
            }
            for (c, ink, back, wide) in cells {
                let left = u32::try_from(col)
                    .unwrap_or(u32::MAX)
                    .saturating_mul(cell.width);
                if col >= shot.grid.0 || left >= grid_w {
                    break;
                }
                let span = cell.width.saturating_mul(u32::try_from(wide).unwrap_or(1));
                let glyph = drawn.entry(c).or_insert_with(|| {
                    if c == ' ' || c.is_control() {
                        return None;
                    }
                    faces
                        .iter()
                        .find(|f| f.has_glyph(c))
                        .and_then(|f| f.draw(&[c], Style::default()))
                });
                for y in 0..cell.height {
                    for x in 0..span {
                        let (px, py) = (left.saturating_add(x), top.saturating_add(y));
                        if px >= grid_w || py >= grid_h {
                            continue;
                        }
                        let color = glyph.as_ref().map_or(back, |g| over(g, x, y, ink, back));
                        picture.put(px, py, color);
                    }
                }
                col = col.saturating_add(wide);
            }
        }
        Ok(picture)
    }

    /// The specimen as text for a terminal that draws no pictures: its
    /// cell, the grid it gives on a display of `display` pixels, how many
    /// of its characters the frit draws itself, and how the helper made the
    /// superscripts and subscripts of [`SCRIPT_LINE`] that the frit draws.
    pub fn summary(&self, display: Option<(u32, u32)>) -> Summary {
        let chars = characters(&self.lines);
        let own = self.frit_faces();
        let covered = chars
            .iter()
            .filter(|&&c| own.iter().any(|f| f.has_glyph(c)))
            .count();
        let grid = display.and_then(|(w, h)| {
            Some((
                w.checked_div(self.cell.width)?,
                h.checked_div(self.cell.height)?,
            ))
        });
        let script = script_line()
            .into_iter()
            .filter(|&(c, _)| own.iter().any(|f| f.has_glyph(c)))
            .find_map(|(c, s)| {
                self.made
                    .iter()
                    .find(|(at, code, _)| *at == s && *code == u32::from(c))
                    .map(|(_, _, how)| how.clone())
            });
        Summary {
            cell: self.cell,
            grid,
            covered,
            of: chars.len(),
            script,
        }
    }
}

/// The color of pixel (`x`, `y`) of a cell that draws `glyph` in `ink` on
/// `back`: the glyph's coverage of `ink` over `back`, or its own color.
fn over(glyph: &vtium_font::Glyph, x: u32, y: u32, ink: [u8; 3], back: [u8; 3]) -> [u8; 3] {
    let Some(px) = glyph.pixel(x, y) else {
        return back;
    };
    let (alpha, color, premultiplied) = match glyph.format() {
        Format::Mask => (px.first().copied().unwrap_or(0), ink, false),
        Format::Rgba => (
            px.get(3).copied().unwrap_or(0),
            [
                px.first().copied().unwrap_or(0),
                px.get(1).copied().unwrap_or(0),
                px.get(2).copied().unwrap_or(0),
            ],
            true,
        ),
    };
    let a = u32::from(alpha);
    let mut out = [0u8; 3];
    for (i, slot) in out.iter_mut().enumerate() {
        let c = u32::from(color.get(i).copied().unwrap_or(0));
        let b = u32::from(back.get(i).copied().unwrap_or(0));
        let ink = if premultiplied {
            c
        } else {
            c.saturating_mul(a) / 255
        };
        let value = ink.saturating_add(b.saturating_mul(255u32.saturating_sub(a)) / 255);
        *slot = u8::try_from(value.min(255)).unwrap_or(255);
    }
    out
}

/// Where `c` is drawn from among `faces`, of which the first `own` are
/// the frit's.
fn origin(faces: &[SetFace], own: usize, c: char) -> Origin {
    match faces.iter().position(|f| f.has_glyph(c)) {
        Some(i) if i < own => Origin::Font,
        Some(_) => Origin::BuiltIn,
        None => Origin::Missing,
    }
}

/// `lines` as cells of a character and its script: none of them a
/// superscript or subscript.
fn plain(lines: &[&str]) -> Vec<Vec<(char, Script)>> {
    lines
        .iter()
        .map(|l| l.chars().map(|c| (c, Script::Baseline)).collect())
        .collect()
}

/// `c`'s glyph in `script`, drawn by the first of `faces` that holds it, of
/// which the first `own` are the frit's. A normal glyph is that face's. A
/// superscript or subscript glyph of the frit's is the one the helper made
/// for it, from `scripts` (ADR-1202 D14), and one of the built-in font's,
/// which draws what the frit lacks, is the one the console makes for it
/// (ADR-1202 D15).
fn glyph_in(
    faces: &[SetFace],
    own: usize,
    scripts: &[(Script, SetFace)],
    (c, script): (char, Script),
) -> Option<vtium_font::Glyph> {
    let i = faces.iter().position(|f| f.has_glyph(c))?;
    let face = faces.get(i)?;
    if script == Script::Baseline {
        return face.draw(&[c], Style::default());
    }
    let variant = Variant {
        style: Style::default(),
        script,
    };
    if i < own {
        return scripts
            .iter()
            .filter(|(s, _)| *s == script)
            .find_map(|(_, f)| f.draw_variant(&[c], variant));
    }
    vtium_font::Font::new(face.clone())
        .drawn_variant(&[c], Width::Narrow, variant)
        .map(|d| d.glyph)
}

/// `lines` drawn with `faces`, the first that holds a character drawing
/// it, in the first face's cell, as many whole lines and columns as fit in
/// `max` pixels; the first `own` of `faces` are the frit's, and its
/// superscripts and subscripts are drawn from `scripts` ([`glyph_in`]). A
/// glyph wider than the cell, as a CJK character, takes two cells, as the
/// console draws it. Where `marked`, each character shows where it comes
/// from: the built-in font's in grey, and a missing one as an empty grey
/// box as wide as the character.
fn lay_out(
    faces: &[SetFace],
    (own, marked): (usize, bool),
    lines: &[Vec<(char, Script)>],
    scripts: &[(Script, SetFace)],
    max: (u32, u32),
) -> Result<Picture, String> {
    let cell = faces
        .first()
        .map(Face::cell)
        .ok_or(crate::words::HELPER_DREW_NOTHING)?;
    let room = max.0.checked_div(cell.width).unwrap_or(0);
    // each line's glyphs and the cells each takes, as many as fit the room
    let laid: Vec<Vec<Placed>> = lines
        .iter()
        .map(|line| {
            let mut used = 0u32;
            line.iter()
                .map(|&(c, script)| {
                    let glyph = glyph_in(faces, own, scripts, (c, script));
                    let wide = u32::try_from(vtium_config_widgets::canvas::width(&c.to_string()))
                        .unwrap_or(1)
                        .clamp(1, 2);
                    let cells = glyph
                        .as_ref()
                        .map_or(wide, |g| g.width().div_ceil(cell.width.max(1)).clamp(1, 2));
                    let (ink, boxed) = match marked.then(|| origin(faces, own, c)) {
                        Some(Origin::BuiltIn) => (MARK, false),
                        Some(Origin::Missing) => (MARK, c != ' '),
                        _ => (INK, false),
                    };
                    Placed {
                        glyph,
                        cells,
                        ink,
                        boxed,
                    }
                })
                .take_while(|p| {
                    used = used.saturating_add(p.cells);
                    used <= room
                })
                .collect()
        })
        .collect();
    let cols = laid
        .iter()
        .map(|l| l.iter().map(|p| p.cells).sum::<u32>())
        .max()
        .unwrap_or(0);
    let (width, height) = whole_cells(
        cell,
        (cols, u32::try_from(laid.len()).unwrap_or(u32::MAX)),
        max,
    )?;
    let shown = height.checked_div(cell.height).unwrap_or(0);
    let stride = usize::try_from(width).unwrap_or(0).saturating_mul(4);
    let mut rgba: Vec<u8> = std::iter::repeat_n([PAPER[0], PAPER[1], PAPER[2], 255], {
        usize::try_from(width.saturating_mul(height)).unwrap_or(0)
    })
    .flatten()
    .collect();
    for (row, line) in laid
        .iter()
        .take(usize::try_from(shown).unwrap_or(0))
        .enumerate()
    {
        let top = u32::try_from(row).unwrap_or(0).saturating_mul(cell.height);
        let mut left = 0u32;
        for p in line {
            let span = cell.width.saturating_mul(p.cells);
            if let Some(glyph) = &p.glyph {
                paint(
                    &mut rgba,
                    stride,
                    glyph,
                    p.ink,
                    (left, top),
                    (span, cell.height),
                );
            } else if p.boxed {
                outline(&mut rgba, stride, p.ink, (left, top), (span, cell.height));
            }
            left = left.saturating_add(span);
        }
    }
    Ok(Picture {
        width,
        height,
        rgba,
    })
}

/// One character laid out: its glyph, the cells it takes, its ink, and
/// whether it is drawn as the empty box of a missing character.
struct Placed {
    glyph: Option<vtium_font::Glyph>,
    cells: u32,
    ink: [u8; 3],
    boxed: bool,
}

/// Draws an empty box of `ink` one pixel inside the cells at `at` of
/// `size` pixels: the mark of a missing character.
fn outline(rgba: &mut [u8], stride: usize, ink: [u8; 3], at: (u32, u32), size: (u32, u32)) {
    let (left, top) = at;
    let (w, h) = size;
    if w < 4 || h < 4 {
        return;
    }
    let (x0, y0, x1, y1) = (1, 1, w.saturating_sub(2), h.saturating_sub(2));
    let mut put = |x: u32, y: u32| {
        let at = usize::try_from(top.saturating_add(y))
            .unwrap_or(0)
            .saturating_mul(stride)
            .saturating_add(
                usize::try_from(left.saturating_add(x))
                    .unwrap_or(0)
                    .saturating_mul(4),
            );
        for (i, c) in ink.iter().enumerate() {
            if let Some(slot) = rgba.get_mut(at.saturating_add(i)) {
                *slot = *c;
            }
        }
    };
    for x in x0..=x1 {
        put(x, y0);
        put(x, y1);
    }
    for y in y0..=y1 {
        put(x0, y);
        put(x1, y);
    }
}

/// Draws `glyph` in `ink` over the paper in `rgba`, `stride` bytes a row,
/// with its top left at `at`, cut to `size` pixels.
fn paint(
    rgba: &mut [u8],
    stride: usize,
    glyph: &vtium_font::Glyph,
    ink: [u8; 3],
    at: (u32, u32),
    size: (u32, u32),
) {
    let (left, top) = at;
    for y in 0..glyph.height().min(size.1) {
        for x in 0..glyph.width().min(size.0) {
            let Some(px) = glyph.pixel(x, y) else {
                continue;
            };
            // coverage, or premultiplied color over the paper
            let (alpha, color) = match glyph.format() {
                Format::Mask => (px.first().copied().unwrap_or(0), ink),
                Format::Rgba => (
                    px.get(3).copied().unwrap_or(0),
                    [
                        px.first().copied().unwrap_or(0),
                        px.get(1).copied().unwrap_or(0),
                        px.get(2).copied().unwrap_or(0),
                    ],
                ),
            };
            let at = usize::try_from(top.saturating_add(y))
                .unwrap_or(0)
                .saturating_mul(stride)
                .saturating_add(
                    usize::try_from(left.saturating_add(x))
                        .unwrap_or(0)
                        .saturating_mul(4),
                );
            for (i, &c) in color.iter().enumerate() {
                let paper = u32::from(PAPER.get(i).copied().unwrap_or(0));
                let a = u32::from(alpha);
                let ink = match glyph.format() {
                    Format::Mask => u32::from(c).saturating_mul(a) / 255,
                    Format::Rgba => u32::from(c),
                };
                let value =
                    ink.saturating_add(paper.saturating_mul(255u32.saturating_sub(a)) / 255);
                if let Some(slot) = rgba.get_mut(at.saturating_add(i)) {
                    *slot = u8::try_from(value.min(255)).unwrap_or(255);
                }
            }
        }
    }
}

#[cfg(test)]
#[expect(
    clippy::indexing_slicing,
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "a test fails by panicking"
)]
mod tests {
    use super::*;
    use crate::scratch::Scratch;

    /// A helper started as an account holds that account's uid and gid in
    /// all four places and no supplementary group, or vtium-config refuses
    /// it: a saved uid of 0 would let it take root back, and a group left
    /// over from root reads what that group may read.
    #[test]
    fn a_helper_started_as_an_account_holds_that_account_alone() {
        let status = |uid: &str, gid: &str, groups: &str| {
            format!("Name:\tvtium-config\nUid:\t{uid}\nGid:\t{gid}\nGroups:\t{groups}\n")
        };
        let nobody = "65534\t65534\t65534\t65534";
        let account = (65534, 65534);
        assert_eq!(holds_account(&status(nobody, nobody, ""), account), Ok(()));
        for (uid, gid, groups, said) in [
            ("65534\t65534\t0\t65534", nobody, "", "uids"),
            (nobody, "65534\t0\t65534\t65534", "", "gids"),
            (nobody, nobody, "0 10", "supplementary groups"),
            ("65534\t65534", nobody, "", "uids"),
        ] {
            let why = holds_account(&status(uid, gid, groups), account).unwrap_err();
            assert!(why.contains(said), "{why}");
        }
        assert!(holds_account("Name:\tx\n", account).is_err());
    }

    // A vtlook with color filters and spatial filters is drawn in its
    // colors and says it leaves the spatial filters out; one with spatial
    // filters alone leaves the pixels as they are and says the same. This
    // build reads no spatial filter, so the test moves a color filter into
    // the spatial list to stand for one.
    #[test]
    fn a_vtlook_with_spatial_filters_is_drawn_in_its_colors_alone() {
        use vtium_settings::vtlook::read_text;
        let tinted = read_text(
            "amber",
            std::path::Path::new("/x/amber.vtlook"),
            b"version = 1\n[color tint]\ncolor = 255,176,0\n",
        )
        .expect("a vtlook that reads");
        let gate = vtium_settings::cullet::Gate::new(
            vtium_settings::cullet::Rule::running_as(0),
            None,
            vtium_settings::batch::Batch::new(Vec::new()),
        );
        let white = || Picture {
            width: 1,
            height: 1,
            rgba: vec![255, 255, 255, 255],
        };
        let draw = |look: &vtium_settings::vtlook::Vtlook| {
            let mut picture = white();
            let outcome = drawn_through(&mut picture, look, std::path::Path::new("/x"), &gate);
            (outcome, picture.rgba)
        };
        let (outcome, rgba) = draw(&tinted);
        assert_eq!(outcome, Outcome::Applied);
        assert_ne!(rgba, white().rgba);
        let mut both = tinted.clone();
        both.spatial = tinted.color.clone();
        let (outcome, rgba) = draw(&both);
        assert_eq!(outcome, Outcome::ColorOnly);
        assert_ne!(rgba, white().rgba);
        let mut spatial = tinted.clone();
        spatial.spatial = std::mem::take(&mut spatial.color);
        let (outcome, rgba) = draw(&spatial);
        assert_eq!(outcome, Outcome::ColorOnly);
        assert_eq!(rgba, white().rgba);
    }

    /// A pipe whose reader is gone.
    struct Closed;

    impl Write for Closed {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::ErrorKind::BrokenPipe.into())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    fn failed_frame(why: &str) -> Vec<u8> {
        let mut bytes = FRAME_FAILED.to_le_bytes().to_vec();
        bytes.extend(u32::try_from(why.len()).unwrap_or(0).to_le_bytes());
        bytes.extend(why.as_bytes());
        bytes
    }

    fn any_request() -> ServeRequest {
        request(
            ASK,
            &FritText {
                name: "tiny".to_owned(),
                text: String::new(),
            },
            Cell {
                width: 8,
                height: 16,
            },
            Vec::new(),
        )
    }

    /// A sample of the built-in fonts alone, as a frit that sends no
    /// glyphs draws.
    fn builtin_only(cell: Cell) -> Sample {
        Sample {
            lines: Vec::new(),
            cell,
            face_height: cell.height,
            sets: Vec::new(),
            script_line: false,
            scripts: Vec::new(),
            made: Vec::new(),
            locale: "C".to_owned(),
        }
    }

    fn shot(
        display: (u32, u32),
        grid: (usize, usize),
        screen: Vec<vtium_config_widgets::canvas::Row>,
        max: (u32, u32),
    ) -> Shot {
        Shot {
            font: "unifont".to_owned(),
            height: 16,
            cell: Cell {
                width: 8,
                height: 16,
            },
            face_height: 16,
            display,
            grid,
            screen,
            palette: "vga".to_owned(),
            color: true,
            max,
            filter: None,
        }
    }

    fn px(p: &Picture, x: u32, y: u32) -> [u8; 3] {
        let at = ((y * p.width + x) * 4) as usize;
        [p.rgba[at], p.rgba[at + 1], p.rgba[at + 2]]
    }

    /// Each cell is drawn in its colors from the palette the shot names,
    /// and the display past the grid in the palette's background.
    #[test]
    fn a_picture_of_the_console_draws_each_cell_in_the_palette_s_colors() {
        use vtium_config_widgets::canvas::Span;
        use vtium_config_widgets::color::{Color, Style};
        let cell = Cell {
            width: 8,
            height: 16,
        };
        let row = vec![
            Span {
                text: " ".to_owned(),
                style: Style::block(Color::Green),
                raw: false,
            },
            Span {
                text: "\u{2588}".to_owned(),
                style: Style::text(Color::Red),
                raw: false,
            },
        ];
        // a 24x40 display holds 3 by 2 cells of 8x16, and the second row's
        // text takes all 3 columns
        let p = builtin_only(cell)
            .screen(&shot((24, 40), (3, 2), vec![row, plain("abc")], (24, 40)))
            .expect("a picture");
        assert_eq!((p.width, p.height), (24, 32));
        // vga's green, its red, then the background past the short row
        assert_eq!(px(&p, 4, 8), [0, 170, 0]);
        assert_eq!(px(&p, 12, 8), [170, 0, 0]);
        assert_eq!(px(&p, 20, 8), [0, 0, 0]);
        // with no color, the block is the default colors
        let mut plain = shot((24, 20), (3, 1), Vec::new(), (24, 20));
        plain.color = false;
        plain.screen = vec![vec![Span {
            text: " ".to_owned(),
            style: Style::block(Color::Green),
            raw: false,
        }]];
        let p = builtin_only(cell).screen(&plain).expect("a picture");
        assert_eq!(px(&p, 4, 8), [0, 0, 0]);
    }

    /// The detailed specimen holds every printable ASCII character, Latin
    /// letters with accents, box drawing and blocks, symbols and arrows,
    /// and Greek, Cyrillic, CJK and emoji, each line at most 40 cells.
    #[test]
    fn the_detailed_specimen_holds_each_range() {
        let all: String = DETAIL.concat();
        for c in ' '..='~' {
            assert!(all.contains(c), "{c:?}");
        }
        for c in [
            'é', 'ß', 'Ł', '“', '─', '╬', '█', '▖', '€', '→', '✓', 'Ω', 'Я', '日', '한', '😀',
        ] {
            assert!(all.contains(c), "{c:?}");
        }
        for line in DETAIL {
            assert!(vtium_config_widgets::canvas::width(line) <= 40, "{line}");
        }
    }

    /// Each character shows where it comes from: one the built-in font
    /// draws is grey, and one nothing draws is an empty grey box.
    #[test]
    fn a_missing_character_is_an_empty_box_and_a_built_in_one_is_grey() {
        let cell = Cell {
            width: 8,
            height: 16,
        };
        let mut sample = builtin_only(cell);
        sample.lines = vec!["\u{2588}\u{10fffd}"];
        assert_eq!(
            sample.origins(),
            [
                ('\u{2588}', Origin::BuiltIn),
                ('\u{10fffd}', Origin::Missing)
            ]
        );
        let p = sample.detailed((64, 16)).expect("a picture");
        assert_eq!((p.width, p.height), (16, 16));
        // the full block in grey; the missing character's box: its edge one
        // pixel in, and paper inside it
        assert_eq!(px(&p, 4, 8), MARK);
        assert_eq!(px(&p, 9, 8), MARK);
        assert_eq!(px(&p, 12, 1), MARK);
        assert_eq!(px(&p, 12, 8), PAPER);
        assert_eq!(px(&p, 8, 8), PAPER);
        // the plain specimen draws the built-in font's glyph in the ink and
        // no box
        let p = sample.picture((64, 16)).expect("a picture");
        assert_eq!(px(&p, 4, 8), INK);
        assert_eq!(px(&p, 9, 8), PAPER);
    }

    /// A row of the screen: `text` in the default colors.
    fn plain(text: &str) -> vtium_config_widgets::canvas::Row {
        vec![vtium_config_widgets::canvas::Span {
            text: text.to_owned(),
            style: vtium_config_widgets::color::Style::PLAIN,
            raw: false,
        }]
    }

    /// A 1024x768 screen of 8x16 cells: a full block in column 3 of row 1,
    /// and letters around it, so that glyphs of several shapes are drawn.
    /// Its content is 19 columns by 4 rows.
    fn sample_shot(max: (u32, u32)) -> Shot {
        let rows = vec![
            plain("vtium ABC xyz 0123"),
            plain("abc\u{2588}defghij"),
            plain("{[(|)]} @#%&"),
            plain("The quick brown fox"),
        ];
        shot((1024, 768), (128, 48), rows, max)
    }

    /// The picture is the screen at one pixel of the console to one pixel
    /// of the picture: where the preview area is smaller than the screen's
    /// content, each pixel of the picture is the screen's pixel at the same
    /// place, from the screen's top left, and a glyph's ink lands where the
    /// console draws it.
    #[test]
    fn a_picture_of_the_console_shows_its_pixels_one_to_one_from_the_top_left() {
        let cell = Cell {
            width: 8,
            height: 16,
        };
        let sample = builtin_only(cell);
        let whole = sample
            .screen(&sample_shot((1024, 768)))
            .expect("the whole screen");
        let part = sample
            .screen(&sample_shot((100, 40)))
            .expect("the part that fits");
        // the full block in column 3 of row 1 covers pixels 24 to 31
        // across and 16 to 31 down, in the default ink, on the console and
        // in the picture alike
        let ink = [170, 170, 170];
        assert_eq!(px(&whole, 28, 24), ink);
        assert_eq!(px(&part, 28, 24), ink);
        assert_eq!(px(&part, 24, 16), ink);
        assert_eq!(px(&part, 31, 31), ink);
        assert_eq!(px(&part, 32, 24), px(&whole, 32, 24));
        // 100x40 holds 12 columns and 2 rows of the content
        assert_eq!((part.width, part.height), (96, 32));
        // every pixel of the part is the screen's pixel at the same place
        for y in 0..part.height {
            for x in 0..part.width {
                assert_eq!(px(&part, x, y), px(&whole, x, y), "at {x},{y}");
            }
        }
        // the letters have ink: the comparison above is not of paper alone
        let lit = (0..part.height)
            .flat_map(|y| (0..part.width).map(move |x| (x, y)))
            .filter(|&(x, y)| px(&part, x, y) == ink)
            .count();
        assert!(lit > 16 * 8 * 2, "{lit}");
    }

    /// The picture is sized as the detailed specimen is: whole character
    /// cells of the screen's content, as many columns and rows as the
    /// preview area holds, and at most [`PICTURE_MAX`]. A bigger cell gives
    /// a bigger picture of the same content.
    #[test]
    fn a_picture_of_the_console_is_whole_cells_of_its_content_and_grows_with_the_cell() {
        let at =
            |cell: (u32, u32), rows: Vec<vtium_config_widgets::canvas::Row>, max: (u32, u32)| {
                let mut s = shot((4000, 3000), (500, 200), rows, max);
                s.cell = Cell {
                    width: cell.0,
                    height: cell.1,
                };
                shown(&s)
            };
        let line = || plain(&"x".repeat(60));
        // one character is one cell, whatever room is left
        assert_eq!(at((8, 16), vec![plain("A")], (440, 224)), Ok((8, 16)));
        // the same content at twice the cell is twice the picture
        let three = || vec![plain("abcde"), plain("fg"), plain("hij")];
        assert_eq!(at((8, 16), three(), (440, 224)), Ok((40, 48)));
        assert_eq!(at((16, 32), three(), (440, 224)), Ok((80, 96)));
        // trailing blanks are not content
        assert_eq!(
            at((8, 16), vec![plain("ab   "), plain("")], (440, 224)),
            Ok((16, 16))
        );
        // content larger than the area: the whole cells the area holds
        assert_eq!(at((8, 16), vec![line(); 20], (440, 224)), Ok((440, 224)));
        assert_eq!(at((8, 16), vec![line(); 20], (300, 100)), Ok((296, 96)));
        assert_eq!(at((14, 32), vec![line(); 20], (440, 240)), Ok((434, 224)));
        // never past the cap
        let wide = || plain(&"x".repeat(300));
        assert_eq!(
            at((8, 16), vec![wide(); 100], (4000, 4000)),
            Ok(PICTURE_MAX)
        );
        // the picture drawn has that size
        let cell = Cell {
            width: 8,
            height: 16,
        };
        let p = builtin_only(cell)
            .screen(&shot((1024, 768), (128, 48), three(), (440, 224)))
            .expect("a picture");
        assert_eq!((p.width, p.height), (40, 48));
        assert_eq!(p.rgba.len(), 40 * 48 * 4);
    }

    /// Where the preview area is less than one line of text high, or less
    /// than one character wide, there is no picture, and the reason says
    /// so.
    #[test]
    fn a_preview_area_smaller_than_one_line_of_text_has_no_picture() {
        let cell = Cell {
            width: 8,
            height: 16,
        };
        let sample = builtin_only(cell);
        let screen =
            |max: (u32, u32)| sample.screen(&shot((1024, 768), (1, 1), vec![plain("A")], max));
        for max in [(440, 15), (7, 224), (0, 0)] {
            assert_eq!(
                screen(max),
                Err(crate::words::NO_LINE_FITS.to_owned()),
                "{max:?}"
            );
        }
        // one line high and one character wide is enough
        let p = screen((8, 16)).expect("one character");
        assert_eq!((p.width, p.height), (8, 16));
    }

    #[test]
    fn a_request_the_helper_closed_on_gives_the_helpers_failure() {
        let mut stdout = std::io::Cursor::new(failed_frame("boom"));
        let sent = send_or_failure(&mut Closed, &mut stdout, &any_request());
        assert_eq!(sent, Err("boom".to_owned()));
    }

    #[test]
    fn a_request_the_helper_closed_on_without_a_failure_gives_the_writes_error() {
        let mut stdout = std::io::Cursor::new(Vec::new());
        let sent = send_or_failure(&mut Closed, &mut stdout, &any_request());
        assert!(
            matches!(&sent, Err(why) if why.starts_with("the font helper: ")),
            "{sent:?}"
        );
    }

    /// A PSF2 font of 128 glyphs 8 wide and `height` high, glyph `g` mapping
    /// the codepoint `g`, its row `y` the byte `g * 7 + y * 3 + seed`, so
    /// each font draws its own glyphs.
    fn psf2(height: u32, seed: u32) -> Vec<u8> {
        let mut f = Vec::new();
        for v in [0x864a_b572u32, 0, 32, 1, 128, height, height, 8] {
            f.extend_from_slice(&v.to_le_bytes());
        }
        for g in 0..128u32 {
            for y in 0..height {
                f.push(u8::try_from((g * 7 + y * 3 + seed) % 256).unwrap_or(0));
            }
        }
        for g in 0..128u8 {
            f.extend_from_slice(&[g, 0xff]);
        }
        f
    }

    // ADR-1202 D14: the detailed specimen's last line draws its
    // superscripts and subscripts as the glyph helper's engine made them,
    // here from the smaller font a script-source= line names, never as
    // another scaler would make them from the normal glyph; and its summary
    // names that font
    // covers: sgr.script
    #[test]
    fn the_script_line_draws_the_glyphs_the_engine_made() {
        let dir = Scratch::new("script-line");
        let (big, small) = (dir.join("big.psf"), dir.join("small.psf"));
        std::fs::write(&big, psf2(16, 0)).expect("a font");
        std::fs::write(&small, psf2(8, 101)).expect("a font");
        let frit = FritText {
            name: "t".to_owned(),
            text: format!(
                "source=file:{}\nscript-source=file:{}\n",
                big.display(),
                small.display()
            ),
        };
        let engine = crate::serve::Engine::load(&frit, &crate::serve::Paths::default(), None)
            .expect("the frit loads");
        let cell = Cell {
            width: 8,
            height: 16,
        };
        let mut want: Vec<u32> = script_line().iter().map(|&(c, _)| u32::from(c)).collect();
        want.sort_unstable();
        want.dedup();
        let normal = engine.draw(cell, &want).expect("draws").expect("a set");
        let (mut scripts, mut made) = (Vec::new(), Vec::new());
        for script in [Script::Super, Script::Sub] {
            let variant = Variant {
                style: Style::default(),
                script,
            };
            let (set, how) = engine
                .draw_made(cell, variant, &[0x32], (&[], false))
                .expect("draws");
            let set = Arc::new(Set::from_bytes(set.expect("a set")).expect("reads"));
            scripts.push((script, set));
            made.extend(how.into_iter().map(|(c, how)| (script, c, how)));
        }
        let sample = Sample {
            lines: Vec::new(),
            cell,
            face_height: 16,
            sets: vec![Arc::new(Set::from_bytes(normal).expect("reads"))],
            script_line: true,
            scripts: scripts.clone(),
            made,
            locale: "C".to_owned(),
        };
        let p = sample.detailed(PICTURE_MAX).expect("a picture");
        assert_eq!(p.height, 16, "the script line alone");
        // x2 + y2 = z2 and H2O and CO2: the 2s are cells 1, 6, 11, 16, 23
        for (col, script) in [
            (1u32, Script::Super),
            (6, Script::Super),
            (11, Script::Super),
            (16, Script::Sub),
            (23, Script::Sub),
        ] {
            let face = scripts
                .iter()
                .find(|(s, _)| *s == script)
                .and_then(|(_, set)| SetFace::new(Arc::clone(set), 16))
                .expect("a face");
            let glyph = face
                .draw_variant(
                    &['2'],
                    Variant {
                        style: Style::default(),
                        script,
                    },
                )
                .expect("the engine's glyph");
            for y in 0..16u32 {
                for x in 0..8u32 {
                    let at = usize::try_from((y * p.width + col * 8 + x) * 4).unwrap_or(0);
                    let lit = glyph.pixel(x, y).is_some_and(|px| px[0] >= 128);
                    let want = if lit { INK } else { PAPER };
                    assert_eq!(
                        p.rgba[at..at + 3],
                        want,
                        "{script:?} 2 in cell {col} at {x},{y}"
                    );
                }
            }
        }
        assert_eq!(
            sample.summary(None).script,
            Some(Made::Named {
                spelling: format!("file:{}", small.display()),
                height: 8,
                multiple: 1,
            })
        );
    }

    /// A folder under the build's `target/`, which nobody else can write,
    /// as the trust rule asks of every folder above a resource, holding
    /// the package's amber preset and two color maps.
    fn effects_folder(name: &str) -> PathBuf {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target")
            .join(format!(
                "vtium-config-preview-{name}-{}",
                std::process::id()
            ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("the folder");
        // a resource's path is absolute, with no `..`
        let dir = std::fs::canonicalize(&dir).expect("the folder's path");
        let amber = std::fs::read(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../vtium/install/looks/amber.vtlook"),
        )
        .expect("the amber preset");
        std::fs::write(dir.join("amber.vtlook"), amber).expect("amber");
        // every color to pure red
        let red = "LUT_3D_SIZE 2\n1 0 0\n1 0 0\n1 0 0\n1 0 0\n1 0 0\n1 0 0\n1 0 0\n1 0 0\n";
        std::fs::write(dir.join("red.cube"), red).expect("red");
        std::fs::write(dir.join("broken.cube"), "LUT_3D_SIZE 2\n1 0\n").expect("broken");
        dir
    }

    /// A picture of a white, a grey and a blue pixel.
    fn three_pixels() -> Picture {
        Picture {
            width: 3,
            height: 1,
            rgba: vec![255, 255, 255, 255, 128, 128, 128, 255, 0, 0, 255, 255],
        }
    }

    fn euid() -> u32 {
        rustix::process::geteuid().as_raw()
    }

    fn draw(dir: &std::path::Path, filter: Filter, active: &[&str]) -> (Picture, Outcome) {
        let mut picture = three_pixels();
        let filtered = Filtered {
            filter,
            active: active.iter().map(|n| dir.join(n)).collect(),
        };
        let outcome = through(
            &mut picture,
            &filtered,
            dir,
            &vtium_settings::Trust::running_as(euid()),
            vtium_settings::cullet::Rule::running_as(euid()),
        );
        (picture, outcome)
    }

    // The amber preset turns the picture amber: white and grey lose most
    // of their blue and keep more red than green, the order of amber's
    // 255,176,0, and each pixel keeps its alpha.
    #[test]
    fn the_amber_preset_turns_the_picture_amber() {
        let dir = effects_folder("amber");
        let (picture, outcome) = draw(
            &dir,
            Filter::Vtlook {
                name: "amber".to_owned(),
                file: dir.join("amber.vtlook"),
            },
            &[],
        );
        assert_eq!(outcome, Outcome::Applied);
        let px = |i: usize| <[u8; 4]>::try_from(&picture.rgba[i * 4..i * 4 + 4]).expect("a pixel");
        for i in [0, 1] {
            let [r, g, b, a] = px(i);
            assert!(r > g && g > b, "pixel {i}: {:?}", px(i));
            assert!(b < 40, "pixel {i}: {:?}", px(i));
            assert_eq!(a, 255);
        }
        assert_ne!(picture, three_pixels());
        let _ = std::fs::remove_dir_all(&dir);
    }

    // A color map the draft holds active draws the picture through its
    // table. One the draft does not hold active counts as missing, as the
    // console's gate treats it, so the picture stays as it is and the
    // outcome says why; so does one whose lines do not read as a table.
    #[test]
    fn a_color_map_draws_only_when_the_draft_holds_it_active() {
        let dir = effects_folder("cube");
        let (picture, outcome) = draw(&dir, Filter::Cube(dir.join("red.cube")), &["red.cube"]);
        assert_eq!(outcome, Outcome::Applied);
        for px in picture.rgba.as_chunks::<4>().0 {
            assert_eq!(*px, [255, 0, 0, 255]);
        }
        let (picture, outcome) = draw(&dir, Filter::Cube(dir.join("red.cube")), &[]);
        assert_eq!(picture, three_pixels());
        assert!(
            matches!(&outcome, Outcome::Failed(why) if why.contains("it is not active")),
            "{outcome:?}"
        );
        let (picture, outcome) = draw(
            &dir,
            Filter::Cube(dir.join("broken.cube")),
            &["broken.cube"],
        );
        assert_eq!(picture, three_pixels());
        assert!(matches!(outcome, Outcome::Failed(_)), "{outcome:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
