//! A case on a machine whose devices are not the case's. Five cases name
//! displays and keyboards by connector, EDID and name, such as `HDMI-A-1
//! GSM:0x5b88:LEFT0001`, and tier 3's guest has others. The runner maps
//! each device the case names onto a device of the guest of the same kind,
//! in order, and the case then names the guest's device wherever it named
//! its own: in its `device` lines, its steps, its checks and its files.
//! vtium-config labels a display by its connector and picks a device by
//! the keys it reports, so the names are what differ.
//!
//! References:
//! - ADR-1516, its second probe: the cases that name devices the guest
//!   lacks map onto the guest's devices, and the runner rewrites their
//!   labels and checks before it plays them.

use std::fmt;

use crate::case::Device;

/// Why a case's devices do not map onto a machine's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unmapped {
    /// The machine has fewer devices of a kind than the case names, so the
    /// case cannot run on that machine. Its words name the case's device.
    Lacks(String),
    /// A `device` line of the case does not read.
    Unreadable(String),
}

impl fmt::Display for Unmapped {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Unmapped::Lacks(why) | Unmapped::Unreadable(why) => f.write_str(why),
        }
    }
}

/// The text of a case, `text`, with each device it names mapped onto one of
/// `guest`'s: its first display onto the guest's first display, its first
/// keyboard onto the guest's first keyboard, and so on. Each `device` line
/// names the guest's device, and every other line names it by the guest's
/// connector, EDID, name and id where it named the case's. A name inside a
/// longer word, such as `DP-1` in `eDP-1`, stays. A case with no `device`
/// line reads as it was. Fails with [`Unmapped::Lacks`], naming the device,
/// when the guest has fewer devices of a kind than the case.
pub fn on_guest(text: &str, guest: &[Device]) -> Result<String, Unmapped> {
    let mut taken = [0usize; KINDS.len()];
    let mut swaps: Vec<(String, String)> = Vec::new();
    let mut out = String::with_capacity(text.len());
    let mut lines = Vec::new();
    for line in text.split_inclusive('\n') {
        let Some(spec) = line.strip_prefix("device ") else {
            lines.push((line, None));
            continue;
        };
        let spec = spec.trim_end();
        let own = Device::parse(spec).map_err(Unmapped::Unreadable)?;
        let kind = kind_of(&own);
        let theirs = guest
            .iter()
            .filter(|g| kind_of(g) == kind)
            .nth(taken[kind])
            .ok_or_else(|| {
                let have = guest.iter().filter(|g| kind_of(g) == kind).count();
                let (one, many) = KINDS[kind];
                Unmapped::Lacks(format!(
                    "the guest has {have} {} for the case's device {spec}",
                    if have == 1 { one } else { many }
                ))
            })?;
        taken[kind] += 1;
        swaps.push((own.name.clone(), theirs.name.clone()));
        // a display's EDID, or an input's id, as each case writes it
        let key = |d: &Device| {
            d.spec
                .split_whitespace()
                .nth(if kind == 1 || kind == 2 { 1 } else { 2 })
                .filter(|k| k.contains(':'))
                .map(str::to_owned)
        };
        if let (Some(a), Some(b)) = (key(&own), key(theirs)) {
            swaps.push((a, b));
        }
        lines.push((line, Some(theirs)));
    }
    // the longest first, so a name never matches the start of a longer one
    swaps.sort_by_key(|s| std::cmp::Reverse(s.0.len()));
    swaps.dedup_by(|a, b| a.0 == b.0);
    for (line, device) in lines {
        match device {
            Some(d) => {
                out.push_str("device ");
                out.push_str(&d.spec);
                out.push('\n');
            }
            None => out.push_str(&swap(line, &swaps)),
        }
    }
    Ok(out)
}

/// The kinds of device, one and many, in the order [`kind_of`] numbers
/// them. A display on a card with no path maps only onto one of the
/// guest's of the same kind, since without a udev daemon only its EDID
/// tells it apart.
const KINDS: [(&str, &str); 4] = [
    ("display", "displays"),
    ("keyboard", "keyboards"),
    ("mouse", "mice"),
    (
        "display on a card with no path",
        "displays on a card with no path",
    ),
];

fn kind_of(d: &Device) -> usize {
    match d.spec.split_whitespace().next() {
        Some("display") if d.identity.card.is_none() => 3,
        Some("display") => 0,
        Some("keyboard") => 1,
        _ => 2,
    }
}

/// `line` with each first of `swaps` that stands on its own, not inside a
/// longer word, replaced by its second, in one pass.
fn swap(line: &str, swaps: &[(String, String)]) -> String {
    let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '-' || c == '_');
    let mut out = String::with_capacity(line.len());
    let mut at = 0;
    'scan: while at < line.len() {
        let rest = &line[at..];
        let before = line[..at].chars().next_back();
        if !word(before) {
            for (from, to) in swaps {
                if from.is_empty() || !rest.starts_with(from.as_str()) {
                    continue;
                }
                let after = rest[from.len()..].chars().next();
                // an EDID ends in its serial, which may be empty, so its
                // last colon may meet the next word's first letter
                if !word(after) || from.ends_with(':') {
                    out.push_str(to);
                    at += from.len();
                    continue 'scan;
                }
            }
        }
        let c = rest.chars().next().unwrap_or_default();
        out.push(c);
        at += c.len_utf8();
    }
    out
}
