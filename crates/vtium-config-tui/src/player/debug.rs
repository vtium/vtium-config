//! Debug mode's folder. vtium-config creates the folder and refuses one
//! that exists, so one run's files never mix with another's. After each
//! step the player writes the screen as text to `step-NNNN.txt`, numbered
//! by the macro's line, and before it the fields the screen shows to
//! `step-NNNN.fields`. Once the TUI first rests, before the macro's first
//! line, it writes the screen it opened on as step 0. Each `Screenshot
//! NAME` writes `NAME.txt`, a live run's log lines go to `live.log`, and a
//! failure writes `failure.txt`. Each of these files but `live.log`
//! appears whole, so a runner that waits for a step's file and then reads
//! it reads the whole screen.
//!
//! References:
//! - ADR-1208 D6: `--macro-debug DIR`, its files, and the folder that
//!   must not exist.
//! - ADR-1518 D3: the screen of step 0, `step-0000.txt`.
//! - ADR-1518 D4: the fields file beside each step file, written first.

use std::io::Write;
use std::path::{Path, PathBuf};

use vtium_config_macro::Name;

use super::words;

/// The folder of one debug run.
#[derive(Debug)]
pub struct Debug {
    dir: PathBuf,
}

impl Debug {
    /// Creates `dir` for a run, and the folders above it where they are
    /// missing. `Err` says why: `dir` exists already, or cannot be made.
    pub fn create(dir: &Path) -> Result<Debug, String> {
        if dir.symlink_metadata().is_ok() {
            return Err(words::debug_exists(dir));
        }
        if let Some(parent) = dir.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent).map_err(|e| cannot(dir, &e))?;
        }
        // create_dir, not create_dir_all, so a folder made in between is
        // refused too
        std::fs::create_dir(dir).map_err(|e| cannot(dir, &e))?;
        Ok(Debug {
            dir: dir.to_path_buf(),
        })
    }

    /// The folder.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Writes the screen after the step on `line` to `step-NNNN.txt`, and
    /// first the fields it shows to `step-NNNN.fields`, one line for each
    /// field: its label, a tab and its value. A runner waits for the step
    /// file, so the fields are in place once it appears. Line 0 is the
    /// screen the TUI opened on, before the macro's first line.
    pub fn step(
        &self,
        line: usize,
        rows: &[String],
        fields: &[(String, String)],
    ) -> Result<(), String> {
        let text: String = fields
            .iter()
            .map(|(label, value)| format!("{label}\t{value}\n"))
            .collect();
        self.write(&format!("step-{line:04}.fields"), &text)?;
        self.write(&format!("step-{line:04}.txt"), &screen_text(rows))
    }

    /// Writes a `Screenshot NAME` to `NAME.txt`.
    pub fn screenshot(&self, name: &Name, rows: &[String]) -> Result<(), String> {
        self.write(&format!("{}.txt", name.as_str()), &screen_text(rows))
    }

    /// Writes the failure report to `failure.txt`.
    pub fn failure(&self, report: &str) -> Result<(), String> {
        self.write("failure.txt", &format!("{report}\n"))
    }

    /// Adds a live run's log line to `live.log`.
    pub fn live(&self, line: &str) -> Result<(), String> {
        let path = self.dir.join("live.log");
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .and_then(|mut f| writeln!(f, "{line}"))
            .map_err(|e| cannot(&path, &e))
    }

    /// Writes `text` to `file` so that the file appears whole: the text
    /// goes to `.file` first, and a rename then gives it its name. A
    /// runner waits for a step's file to know that the step has played,
    /// and reads it at once, so a file that had its name while still empty
    /// would give the runner an empty screen. A name that starts with a
    /// dot is never one of the folder's own files, since no NAME of a
    /// Screenshot starts with one.
    fn write(&self, file: &str, text: &str) -> Result<(), String> {
        let path = self.dir.join(file);
        let partial = self.dir.join(format!(".{file}"));
        std::fs::write(&partial, text)
            .and_then(|()| std::fs::rename(&partial, &path))
            .map_err(|e| cannot(&path, &e))
    }
}

/// The screen as text, one line for each row.
fn screen_text(rows: &[String]) -> String {
    let mut out = rows.join("\n");
    out.push('\n');
    out
}

fn cannot(path: &Path, e: &std::io::Error) -> String {
    words::cannot_write(path, e)
}
