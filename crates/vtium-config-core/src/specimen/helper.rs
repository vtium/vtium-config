//! The font helper as the specimen starts it, the program
//! `vtium-font-helper` under its own sandbox: its frames read, its requests written, the account it
//! runs as checked, the wait it is given, and the asks for a frit's cell
//! and glyphs.
//!
//! References:
//! - ADR-1201 D4: the glyph engine runs in the helper the console starts.
//! - ADR-1200 D15: the helper runs as `nobody` when its caller runs as root.
//! - ADR-1202 D14: the ask for superscripts and subscripts, and how each was made.

use std::ffi::OsString;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::Arc;
use std::sync::mpsc;

use vtium_font::set::Set;
use vtium_font::{Cell, Script};

use crate::made::Made;
use crate::serve::{
    ASK, ASK_MADE, FRAME_BYTES_MAX, FRAME_DONE, FRAME_FAILED, FRAME_GLYPHS, FRAME_MADE,
    FRAME_NO_OWN_CELL, FRAME_NO_TEXT_FONT, FRAME_OUTLINE_CELL, FRAME_OWN_CELL, FritText, OWN_CELL,
    ServeRequest,
};

use super::HELPER_WAIT;

/// How to start the font helper the console starts, `vtium-font-helper`:
/// its program, and the options that name where it finds sources, as the
/// command line named them.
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

pub(super) fn text(payload: &[u8]) -> String {
    String::from_utf8_lossy(payload).into_owned()
}

/// A request about `frit`, its glyphs, if it asks for any, normal ones.
pub(super) fn request(
    kind: u32,
    frit: &FritText,
    cell: Cell,
    codepoints: Vec<u32>,
) -> ServeRequest {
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

pub(super) fn send(stdin: &mut dyn Write, r: &ServeRequest) -> Result<(), String> {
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
pub(super) fn send_or_failure(
    stdin: &mut dyn Write,
    stdout: &mut dyn Read,
    r: &ServeRequest,
) -> Result<(), String> {
    send(stdin, r).map_err(|why| failure_sent(stdout).unwrap_or(why))
}

/// The failure the helper sent before its frames end, if it sent one.
pub(super) fn failure_sent(stdout: &mut dyn Read) -> Option<String> {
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
    let cannot = |e| crate::words::cannot_start_helper(helper.program.display(), e);
    let mut command =
        Command::new(crate::host::program(helper.program.as_os_str()).map_err(cannot)?);
    if let Some((uid, gid)) = account {
        command.uid(uid).gid(gid);
    }
    let mut child = command
        .args(&helper.options)
        .env_clear()
        .current_dir("/")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(cannot)?;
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
pub(super) fn holds_account(status: &str, (uid, gid): (u32, u32)) -> Result<(), String> {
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
pub(super) fn with_helper<T: Send + 'static>(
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

/// Asks the helper on `stdin` and `stdout` for `frit`'s cell at `height`
/// pixels: the cell, and the height its faces are drawn at, which is the
/// cell's height for an outline frit, and whether to keep a bitmap strike.
pub(super) fn ask_cell(
    stdin: &mut dyn Write,
    stdout: &mut dyn Read,
    frit: &FritText,
    height: u32,
) -> Result<(Cell, u32, bool), String> {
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
                    true,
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
                    false,
                ));
            }
            FRAME_NO_OWN_CELL | FRAME_NO_TEXT_FONT => {
                let cell = Cell {
                    width: (height / 2).max(1),
                    height,
                };
                return Ok((cell, height, false));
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
pub(super) fn ask_glyphs(
    stdin: &mut dyn Write,
    stdout: &mut dyn Read,
    frit: &FritText,
    cell: Cell,
    style: vtium_font::Style,
    codepoints: Vec<u32>,
) -> Result<Vec<Arc<Set>>, String> {
    let mut ask = request(ASK, frit, cell, codepoints);
    ask.style = style;
    ask_sets(stdin, stdout, &ask).map(|(sets, _)| sets)
}

/// Asks the helper on `stdin` and `stdout` for the glyphs of `codepoints`
/// and of `clusters` in `frit` at `cell`, each cluster shaped once and
/// drawn across the cells the console gives it under its `cluster-width`
/// rule `cluster_width`: each set it sends.
pub(super) fn ask_card_glyphs(
    stdin: &mut dyn Write,
    stdout: &mut dyn Read,
    frit: &FritText,
    cell: Cell,
    ((codepoints, clusters), cluster_width): ((Vec<u32>, Vec<Vec<u32>>), vtium_term::ClusterWidth),
) -> Result<Vec<Arc<Set>>, String> {
    let ask = ServeRequest {
        clusters,
        cluster_width,
        ..request(ASK, frit, cell, codepoints)
    };
    ask_sets(stdin, stdout, &ask).map(|(sets, _)| sets)
}

/// Asks the helper on `stdin` and `stdout` for the glyphs of `codepoints`
/// in `frit` at `cell` in `script`, a superscript or subscript, and how it
/// made each (ADR-1202 D14): each set it sends, and the codepoints and ways
/// its made frame names.
pub(super) fn ask_made(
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A test never starts the host's vtium-config as the font helper:
    /// the test build refuses it before it starts.
    #[test]
    fn a_test_build_starts_no_host_helper() {
        let started = start(&Helper::at("/usr/bin/vtium-config"));
        let why = started.err().unwrap_or_default();
        assert!(why.contains("never runs the host's"), "{why}");
    }
}
