//! The judge of the checks that read files: the installed vtium.conf and
//! batch.conf, and the person's draft.

use std::collections::BTreeMap;
use std::path::Path;

use crate::case::Device;
use crate::check::{FileCheck, Section, Which};

/// The files a check reads, as they are at one moment.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Files {
    /// Every file under /etc/vtium, by its path under that folder, such as
    /// `vtium.conf` or `fonts/mono.vtfrit`.
    pub etc: BTreeMap<String, String>,
    /// The person's draft, `None` when there is no draft.
    pub draft: Option<String>,
}

impl Files {
    /// Reads the files from a folder that holds a copy of /etc/vtium as
    /// `etc/` and the draft as the file `draft`.
    pub fn read(dir: &Path) -> Result<Files, String> {
        let fail = |path: &Path, e: std::io::Error| format!("{}: {e}", path.display());
        let mut etc = BTreeMap::new();
        let top = dir.join("etc");
        let mut folders = vec![top.clone()];
        while let Some(folder) = folders.pop() {
            let entries = match std::fs::read_dir(&folder) {
                Ok(entries) => entries,
                // a machine with nothing installed has no /etc/vtium
                Err(e) if e.kind() == std::io::ErrorKind::NotFound && folder == top => {
                    if !dir.is_dir() {
                        return Err(fail(dir, e));
                    }
                    break;
                }
                Err(e) => return Err(fail(&folder, e)),
            };
            for entry in entries {
                let path = entry.map_err(|e| fail(&folder, e))?.path();
                if path.is_dir() {
                    folders.push(path);
                    continue;
                }
                // a socket or a pipe holds no text a check reads, such as
                // the control socket of the stand-in machine's console
                if !path.is_file() {
                    continue;
                }
                let name = path
                    .strip_prefix(&top)
                    .ok()
                    .and_then(|p| p.to_str())
                    .ok_or_else(|| format!("{} is not named in UTF-8", path.display()))?;
                let bytes = std::fs::read(&path).map_err(|e| fail(&path, e))?;
                etc.insert(
                    name.to_owned(),
                    String::from_utf8_lossy(&bytes).into_owned(),
                );
            }
        }
        let path = dir.join("draft");
        let draft = match std::fs::read_to_string(&path) {
            Ok(text) => Some(text),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(fail(&path, e)),
        };
        Ok(Files { etc, draft })
    }
}

/// Whether `check` holds over `files`, or what was found instead.
/// `devices` are the machine's displays and input devices, which a check
/// of where a device reaches places under the file's rules.
pub fn judge(check: &FileCheck, files: &Files, devices: &[Device]) -> Result<(), String> {
    let file = |which: Which| -> (&'static str, Option<&str>) {
        match which {
            Which::Draft => ("the draft", files.draft.as_deref()),
            Which::Installed => (
                "the installed vtium.conf",
                files.etc.get("vtium.conf").map(String::as_str),
            ),
            Which::Batch => (
                "the installed batch.conf",
                files.etc.get("batch.conf").map(String::as_str),
            ),
        }
    };
    // a check of a value or a place needs the file, where a check that a
    // text is missing holds without it
    let needed = |which: Which| -> Result<(&'static str, &str), String> {
        match file(which) {
            (what, Some(body)) => Ok((what, body)),
            (what, None) => Err(format!("there is no {}", what.trim_start_matches("the "))),
        }
    };
    match check {
        FileCheck::Text {
            file: which,
            has,
            text,
        } => {
            let (what, body) = file(*which);
            if body.is_none() && *has {
                needed(*which)?;
            }
            let body = body.unwrap_or_default();
            if body.contains(text.as_str()) != *has {
                let verb = if *has { "lacks" } else { "has" };
                return Err(format!("{what} {verb} {text:?}:\n{body}"));
            }
        }
        FileCheck::Value {
            file: which,
            section,
            key,
            value,
        } => {
            let (what, body) = needed(*which)?;
            let (got, whose) = match section {
                // a head names its look in its own section
                Section::Head(head) if key == "look" => (
                    section_value(body, &format!("[display-group {head}]"), key),
                    format!("the head {head}"),
                ),
                Section::Head(head) => (head_value(body, head, key), format!("the head {head}")),
                Section::Look(look) => (
                    section_value(body, &format!("[look {look}]"), key),
                    format!("the look {look}"),
                ),
            };
            if got.as_deref() != Some(value.as_str()) {
                let got = got.map_or_else(|| "none".to_owned(), |g| format!("{g:?}"));
                return Err(format!(
                    "in {what}, {whose} has {key} = {got}, not {value}:\n{body}"
                ));
            }
        }
        FileCheck::Reaches {
            file: which,
            device,
            place,
            ..
        } => {
            let (what, body) = needed(*which)?;
            let got = placed(body, devices, device)?;
            if got != *place {
                return Err(format!(
                    "under {what}, vtium puts {device} on {got}, not {place}:\n{body}"
                ));
            }
        }
    }
    Ok(())
}

/// The value vtium takes for `key` on the head `head` when it runs the
/// file `text`: the head's own section, else its look's, else the top
/// level's. vtium runs what survives of a file with errors, so the value
/// comes from what survives.
fn head_value(text: &str, head: &str, key: &str) -> Option<String> {
    let config = vtium_settings::sections(text.as_bytes()).map(|r| r.parsed.config);
    let section = config.as_ref().and_then(|c| {
        let h = c.head(head)?;
        c.settings(h)
            .into_iter()
            .find(|(_, s)| s.key.name == key)
            .map(|(_, s)| s.value.clone())
    });
    section.or_else(|| vtium_settings::setting(text, key))
}

/// The value that the section of `text` headed `heading` sets for `key`.
fn section_value(text: &str, heading: &str, key: &str) -> Option<String> {
    let body: String = text
        .lines()
        .skip_while(|l| l.trim() != heading)
        .skip(1)
        .take_while(|l| !l.trim_start().starts_with('['))
        .map(|l| format!("{l}\n"))
        .collect();
    vtium_settings::setting(&body, key)
}

/// Where vtium puts the device named `name` among `devices` when it runs
/// the file `text`: the name of the head it reaches, or `roams`,
/// `ignored` or `off`.
fn placed(text: &str, devices: &[Device], name: &str) -> Result<String, String> {
    use vtium_settings::Place;
    let config = vtium_settings::sections(text.as_bytes())
        .map(|r| r.parsed.config)
        .ok_or("vtium cannot read the file")?;
    let i = devices
        .iter()
        .position(|d| d.name == name)
        .ok_or_else(|| format!("the machine connects no device {name:?}"))?;
    let ids: Vec<_> = devices.iter().map(|d| d.identity.clone()).collect();
    let placement = config.place(&ids, None);
    Ok(match placement.placed.get(i).map(|p| p.place) {
        Some(Place::Head(h)) => config
            .heads
            .get(h)
            .map_or_else(|| format!("head {h}"), |h| h.name.clone()),
        Some(Place::DefaultHead) => "console".to_owned(),
        Some(Place::Roaming) => "roams".to_owned(),
        Some(Place::Ignore) => "ignored".to_owned(),
        Some(Place::Off) => "off".to_owned(),
        other => format!("{other:?}"),
    })
}

/// Whether the files `now` are as they were at the start, or which of
/// them changed.
pub fn unchanged(start: &Files, now: &Files) -> Result<(), String> {
    let mut moved = Vec::new();
    for (path, text) in &now.etc {
        match start.etc.get(path) {
            None => moved.push(format!("{path} is new:\n{text}")),
            Some(was) if was != text => moved.push(format!("{path} is now:\n{text}")),
            Some(_) => {}
        }
    }
    moved.extend(
        start
            .etc
            .keys()
            .filter(|path| !now.etc.contains_key(*path))
            .map(|path| format!("{path} is gone")),
    );
    match (&start.draft, &now.draft) {
        (Some(_), None) => moved.push("the draft is gone".to_owned()),
        (None, Some(text)) => moved.push(format!("the draft is new:\n{text}")),
        (Some(was), Some(text)) if was != text => moved.push(format!("the draft is now:\n{text}")),
        _ => {}
    }
    if moved.is_empty() {
        Ok(())
    } else {
        Err(format!("a lookup changed things: {}", moved.join("\n")))
    }
}
