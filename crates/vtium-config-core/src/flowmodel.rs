//! The flow of a draft with the devices present placed on it (ADR-1403
//! D7, D8): [`build`] makes the Flow view's model, [`Flow`],
//! from a draft's text and the devices [`present`] reads, and [`text`]
//! and [`json`] print it for `vtium config flow`.
//!
//! Each device is placed by the first rule that matches it, through
//! vtium-settings's own walk over the rules, and the devices are mapped
//! into the identities the rules match by vtium-devices, the functions
//! the console and `vtium check-config` place them with, so the view, the
//! check and the console agree on where a device goes.

use std::fmt::Write as _;
use std::path::Path;

use vtium_platform::listing::{self, Roots};
use vtium_settings::{By, Identity, Kind as IdKind, Policy, Warning, WhenDisplayLost, split};

use crate::flow::{Base, Device, Draft, Flow, Head, Kind, Look, Rule, RuleState, Target, general};
use crate::ops::RuleText;

/// The devices present, and whether a udev daemon runs, which the keys
/// `path`, `serial`, `card`, `connector` and `udev` need.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Present {
    pub devices: Vec<Identity>,
    pub udev: bool,
}

/// The devices of seat0 under `roots`, read from sysfs and udev's database
/// without privilege, opening nothing under `/dev`, and whether the udev
/// daemon whose control socket is `control` runs.
pub fn present(roots: &Roots, control: &Path) -> Present {
    Present {
        devices: vtium_devices::devices(&listing::list(roots, vtium_devices::SEAT)),
        udev: vtium_devices::udev_daemon_runs(control),
    }
}

/// A rule of `[rules]` as the file writes it, whether or not vtium keeps
/// it: its line and its words.
struct Written {
    line: usize,
    rule: RuleText,
}

/// Every rule line of `text`'s `[rules]` sections, in order, numbered as
/// the section writer and the commands number them, including the lines
/// vtium cannot read, which keep their words as best they read.
fn written_rules(text: &str) -> Vec<Written> {
    let lines: Vec<&str> = text.lines().collect();
    vtium_settings::rule_lines(text)
        .into_iter()
        .map(|line| {
            let body = lines
                .get(line.saturating_sub(1))
                .copied()
                .unwrap_or_default();
            let rule = RuleText::read(body).unwrap_or_else(|| {
                let content = body.split(" #").next().unwrap_or_default().trim();
                let (head, target) = content.rsplit_once("->").unwrap_or((content, ""));
                let mut words = head.split_whitespace();
                RuleText {
                    kind: words.next().unwrap_or("input").to_owned(),
                    selector: words.collect::<Vec<_>>().join(" "),
                    target: target.trim().to_owned(),
                }
            });
            Written { line, rule }
        })
        .collect()
}

/// A display's name: its connector, else `display`.
fn display_name(id: &Identity) -> String {
    id.connector.clone().unwrap_or_else(|| "display".to_owned())
}

/// An input's name: the name it reports, else `input`.
fn input_name(id: &Identity) -> String {
    id.name.clone().unwrap_or_else(|| "input".to_owned())
}

/// What tells a device apart under its name: a display's EDID serial,
/// else its connector's path; an input's port, else its classes.
fn detail(id: &Identity) -> String {
    match id.kind {
        IdKind::Display => id
            .edid
            .as_ref()
            .map(|e| e.serial.clone())
            .or_else(|| id.connector_path.clone())
            .unwrap_or_default(),
        IdKind::Input => id.path.clone().unwrap_or_else(|| {
            vtium_settings::Class::ALL
                .into_iter()
                .filter(|c| id.classes.has(*c))
                .map(|c| c.name())
                .collect::<Vec<_>>()
                .join(", ")
        }),
    }
}

/// The base card: the keys `text`'s top level sets, each once with the
/// value its last line gives, and how many keys of the table are left at
/// their defaults.
fn base(text: &str) -> Base {
    let mut set: Vec<(String, String)> = Vec::new();
    // the keys a line sets by name, which an old name never replaces
    let mut renamed_over: Vec<String> = Vec::new();
    for (_, line) in split(text.as_bytes()).top_lines() {
        let Some(read) = vtium_settings::key_line(line) else {
            continue;
        };
        let key = String::from_utf8_lossy(read.key).into_owned();
        if key == "version" {
            continue;
        }
        // a key binding set by its old name shows under its new name, and
        // its own line wins (ADR-1005 D10)
        let (key, old) = match vtium_settings::keys::renamed(&key) {
            Some((_, k)) => (k.name.to_owned(), true),
            None => (key, false),
        };
        if old && renamed_over.contains(&key) {
            continue;
        }
        let value = read
            .value
            .map(|v| String::from_utf8_lossy(&v).into_owned())
            .unwrap_or_default();
        if !old {
            renamed_over.push(key.clone());
        }
        set.retain(|(k, _)| *k != key);
        set.push((key, value));
    }
    let in_files = vtium_settings::keys::KEYS
        .iter()
        .filter(|k| k.scope == vtium_settings::keys::Scope::Anywhere)
        .count();
    let counted = set
        .iter()
        .filter(|(k, _)| {
            let name = k.strip_prefix("no-").unwrap_or(k);
            vtium_settings::keys::find(name)
                .is_some_and(|k| k.scope == vtium_settings::keys::Scope::Anywhere)
        })
        .count();
    Base {
        defaults: in_files.saturating_sub(counted),
        set,
    }
}

/// `when-display-lost` as the file writes it.
fn when_lost(w: WhenDisplayLost) -> String {
    match w {
        WhenDisplayLost::Keep => "keep".to_owned(),
        WhenDisplayLost::Hangup => "hangup".to_owned(),
        WhenDisplayLost::HangupAfter(s) => format!("hangup {s}"), // not on screen: a value of vtium.conf
    }
}

/// The flow of the draft `text` with the devices `present` placed on it,
/// and `draft`, how it stands against the installed file.
pub fn build(text: &str, present: &Present, draft: Option<Draft>) -> Flow {
    let reading = vtium_settings::sections(text.as_bytes());
    let config = reading
        .as_ref()
        .map(|r| r.parsed.config.clone())
        .unwrap_or_else(vtium_settings::Config::builtin);
    let warnings: Vec<Warning> = reading
        .as_ref()
        .map(|r| r.parsed.warnings.clone())
        .unwrap_or_default();
    let written = if reading.is_some() {
        written_rules(text)
    } else {
        written_rules(vtium_settings::TEMPLATE)
    };
    let index_of_line = |line: usize| written.iter().position(|w| w.line == line);
    let needs_udev: Vec<usize> = config.needs_udev().into_iter().map(|(l, _)| l).collect();

    // each device present, placed by its first matching rule
    let mut displays = Vec::new();
    let mut inputs = Vec::new();
    for id in &present.devices {
        let rule = match config.walk(id).by {
            By::Rule(line) => index_of_line(line),
            _ => None,
        };
        let (name, list) = match id.kind {
            IdKind::Display => (display_name(id), &mut displays),
            IdKind::Input => (input_name(id), &mut inputs),
        };
        list.push(Device {
            name,
            detail: detail(id),
            // the keys vtium's state file gives the device, from one function
            keys: vtium_settings::state::match_keys(id),
            found: true,
            rule,
        });
    }
    let first_match_of = |i: usize| displays.iter().chain(&inputs).any(|d| d.rule == Some(i));

    let rules: Vec<Rule> = written
        .iter()
        .enumerate()
        .map(|(i, w)| {
            let kind = if w.rule.kind == "display" {
                Kind::Display
            } else {
                Kind::Input
            };
            let kept = config.rules.iter().any(|r| r.line == w.line);
            let error = reading.as_ref().and_then(|r| {
                r.errors
                    .errors
                    .iter()
                    .find(|e| e.line == Some(w.line))
                    .map(|e| e.problem.to_string())
            });
            let shadowed = warnings.iter().find_map(|warning| match warning {
                Warning::Shadowed { line, by } if *line == w.line => index_of_line(*by),
                _ => None,
            });
            let state = match (kept, error) {
                (false, error) => {
                    RuleState::Error(error.unwrap_or_else(|| crate::words::RULE_IGNORED.to_owned()))
                }
                _ if !present.udev && needs_udev.contains(&w.line) => RuleState::NeedsUdev,
                _ if shadowed.is_some() => RuleState::Shadowed(shadowed.unwrap_or_default()),
                _ if first_match_of(i) => RuleState::Matches,
                _ => RuleState::MatchesNothing,
            };
            Rule {
                kind,
                line: w.line,
                selector: w.rule.selector.clone(),
                target: w.rule.target.clone(),
                state,
            }
        })
        .collect();

    // a rule that names one device stands for it while it is unplugged
    for (i, rule) in rules.iter().enumerate() {
        if general(&rule.selector) {
            continue;
        }
        let list = match rule.kind {
            Kind::Display => &mut displays,
            Kind::Input => &mut inputs,
        };
        let matcher = config.rules.iter().find(|r| r.line == rule.line);
        let named = present
            .devices
            .iter()
            .any(|id| matcher.is_some_and(|r| r.kind == id.kind && r.matcher.matches(id)));
        if !named {
            let value = rule
                .selector
                .split_once(':')
                .map_or(rule.selector.as_str(), |(_, v)| v);
            let missing = Device {
                name: value.to_owned(),
                detail: String::new(),
                keys: vec![rule.selector.clone()],
                found: false,
                rule: Some(i),
            };
            list.push(missing);
        }
    }

    let heads = config
        .heads
        .iter()
        .enumerate()
        .map(|(i, h)| {
            let mut keys = Vec::new();
            if let Some(login) = &h.login {
                keys.push(("login".to_owned(), login.clone()));
            }
            if h.when_display_lost != WhenDisplayLost::Keep {
                keys.push((
                    "when-display-lost".to_owned(),
                    when_lost(h.when_display_lost),
                ));
            }
            if let Some(isolated) = h.isolated {
                keys.push((
                    "isolated".to_owned(),
                    if isolated { "yes" } else { "no" }.to_owned(),
                ));
            }
            // `switch-on-enter` is `no` unless the file turns it on
            // (ADR-1401, "Enter on a head's own keyboard")
            if h.switch_on_enter {
                keys.push(("switch-on-enter".to_owned(), "yes".to_owned()));
            }
            // the VTs the head runs on, none for every VT (ADR-1403 D4)
            if !h.vts.is_empty() {
                let vts: Vec<String> = h.vts.iter().map(u16::to_string).collect();
                keys.push(("vt".to_owned(), vts.join(" ")));
            }
            Head {
                name: h.name.clone(),
                consoles: h.consoles,
                look: h.look.clone(),
                keys,
                isolated: config.isolated(i),
            }
        })
        .collect();
    let looks = config
        .looks
        .iter()
        .map(|l| {
            let value = |key: &str| {
                l.settings
                    .iter()
                    .find(|s| s.key.name == key)
                    .map(|s| (s.value.clone(), s.line))
            };
            let frit = value("font-name");
            let problem = warnings.iter().find_map(|w| match w {
                Warning::MissingFrit { line, .. }
                    if frit.as_ref().is_some_and(|(_, l)| l == line) =>
                {
                    Some(w.to_string())
                }
                _ => None,
            });
            Look {
                name: l.name.clone(),
                frit: frit.map(|(f, _)| f).unwrap_or_default(),
                points: value("font-size")
                    .and_then(|(v, _)| v.parse().ok())
                    .unwrap_or(0),
                keys: l
                    .settings
                    .iter()
                    .filter(|s| !matches!(s.key.name, "font-name" | "font-size"))
                    .map(|s| (s.key.name.to_owned(), s.value.clone()))
                    .collect(),
                vtlook: l.vtlook.clone(),
                fonts: Vec::new(),
                problem,
            }
        })
        .collect();
    Flow {
        base: base(text),
        displays,
        inputs,
        rules,
        heads,
        looks,
        active: None,
        policy: match config.policy {
            Policy::Open => "open".to_owned(),
            Policy::Closed => "closed".to_owned(),
        },
        draft,
        read: true,
        labels: config
            .labels
            .iter()
            .map(|l| {
                let kind = match l.kind {
                    vtium_settings::Kind::Display => Kind::Display,
                    vtium_settings::Kind::Input => Kind::Input,
                };
                (kind, l.selector.clone(), l.text.clone())
            })
            .collect(),
    }
}

/// The words of a rule's state, as the view and `flow` print them; empty
/// for a rule that matches a device present.
pub fn state_words(flow: &Flow, rule: &Rule) -> String {
    match &rule.state {
        RuleState::Matches => String::new(),
        RuleState::MatchesNothing if general(&rule.selector) => match rule.kind {
            Kind::Display => crate::words::NO_DISPLAY_MATCHES.to_owned(),
            Kind::Input => crate::words::NO_DEVICE_MATCHES.to_owned(),
        },
        RuleState::MatchesNothing => crate::words::NOT_CONNECTED.to_owned(),
        RuleState::Shadowed(by) => crate::words::matches_first(by.saturating_add(1)),
        RuleState::NeedsUdev => crate::words::NEEDS_UDEV.to_owned(),
        RuleState::Error(why) => why.clone(),
    }
    .to_owned()
        + match flow.target(rule) {
            Target::Missing if !matches!(rule.state, RuleState::Error(_)) => {
                crate::words::HEAD_NOT_FOUND
            }
            _ => "",
        }
}

/// The first line of `flow` and of the status line: the draft's name and
/// state against the installed file, the count of its `batch` changes to
/// the active resources and of its `frits`, the font set changes, and its
/// problems. A draft that changes the active resources or holds a font
/// set change is not the same as installed, even when its text is.
///
/// References:
/// - ADR-1403 D8: the state line counts a draft's changes beside vtium.conf.
pub fn state_line(
    name: &str,
    state: &crate::drafts::State,
    beside: crate::drafts::Beside,
    problems: usize,
) -> String {
    let problems = crate::words::problems(problems);
    // a draft is the same as installed only when its text is the
    // installed file's and nothing waits beside it
    let words = std::iter::once(match state {
        crate::drafts::State::Same if !beside.is_empty() => None,
        state => Some(state.words()),
    })
    .flatten()
    .chain(beside.words())
    .collect::<Vec<_>>()
    .join(", ");
    crate::words::state_line(name, &words, &problems)
}

/// Whether `vtium config rule add` takes `key` as it is in a rule of
/// `kind`: the key is one word with no `#`, which would start a comment,
/// and the rule reader reads it.
fn rule_takes(kind: Kind, key: &str) -> bool {
    let kind = match kind {
        Kind::Display => "display",
        Kind::Input => "input",
    };
    let one_word = !key
        .chars()
        .any(|c| c.is_whitespace() || c.is_control() || c == '#');
    one_word && crate::ops::rule_add("", &format!("{kind} {key} -> h"), None).is_ok() // not on screen: a rule tried on the rule reader
}

/// The flow as `vtium config flow` prints it, under `first`, the state
/// line. Under each connected device it prints the device's match keys,
/// one a line and the strongest first, so that a person can give any of
/// them to `vtium config rule add` as it is. It leaves out a key that a
/// rule cannot hold, such as an EDID serial with a space in it, which
/// `flow --json` still lists.
///
/// References:
/// - ADR-1401 D12, the Detect row: `flow`'s text form prints each device's match keys, the strongest first.
pub fn text(flow: &Flow, first: &str, missing: &[String]) -> String {
    let mut out = format!("{first}\n");
    let device = |out: &mut String, d: &Device, kind: Kind| {
        let mut line = format!("  {}", d.name);
        if !d.detail.is_empty() {
            let _ = write!(line, " ({})", d.detail);
        }
        if !d.found {
            line.push_str(" * ");
            line.push_str(crate::words::NOT_CONNECTED);
        }
        match d.rule {
            Some(r) => {
                let _ = write!(line, " {}", crate::words::sent_by_rule(r.saturating_add(1)));
            }
            None => {
                let _ = write!(line, " {}", crate::words::sent_by_policy(&flow.policy));
            }
        }
        let _ = writeln!(out, "{line}");
        // a device a rule names and nothing connects has no keys of its own
        if d.found {
            for key in d.keys.iter().filter(|k| rule_takes(kind, k)) {
                let _ = writeln!(out, "    {key}");
            }
        }
    };
    let rules = |out: &mut String, kind: Kind| {
        for (i, r) in flow.rules_of(kind) {
            let words = state_words(flow, r);
            let mut line = format!(
                "  {} {} {} -> {}",
                i.saturating_add(1),
                match kind {
                    Kind::Display => "display",
                    Kind::Input => "input",
                },
                r.selector,
                r.target
            );
            if !words.is_empty() {
                let _ = write!(line, " ({words})");
            }
            let _ = writeln!(out, "{line}");
        }
    };
    out.push_str("displays\n");
    for d in &flow.displays {
        device(&mut out, d, Kind::Display);
    }
    out.push_str(crate::words::DISPLAY_RULES);
    out.push('\n');
    rules(&mut out, Kind::Display);
    out.push_str("heads\n");
    for h in &flow.heads {
        let mut line = format!(
            "  {}",
            crate::words::head_line(&h.name, &crate::words::consoles(h.consoles), &h.look)
        );
        for (k, v) in &h.keys {
            let _ = write!(line, ", {k} {v}");
        }
        let _ = writeln!(out, "{line}");
    }
    out.push_str("looks\n");
    for (i, l) in flow.looks.iter().enumerate() {
        let mut line = format!("  {}:", l.name);
        if !l.frit.is_empty() {
            let _ = write!(line, " frit {}", l.frit); // not on screen: the key and value as vtium.conf writes them
        }
        if l.points > 0 {
            let _ = write!(line, " {}", crate::words::points(l.points));
        }
        if l.frit.is_empty() && l.points == 0 {
            line.push(' ');
            line.push_str(crate::words::TOP_FONT_SET);
        }
        if !flow.used(i) {
            line.push_str(&format!(" ({})", crate::words::NO_HEAD_USES_IT));
        }
        if let Some(p) = &l.problem {
            let _ = write!(line, " ({p})");
        }
        let _ = writeln!(out, "{line}");
    }
    out.push_str(crate::words::INPUT_RULES);
    out.push('\n');
    rules(&mut out, Kind::Input);
    out.push_str(crate::words::INPUT_DEVICES);
    out.push('\n');
    for d in &flow.inputs {
        device(&mut out, d, Kind::Input);
    }
    let _ = writeln!(out, "{}", crate::words::policy(&flow.policy));
    for m in missing {
        let _ = writeln!(out, "{}", crate::words::missing(m));
    }
    out
}

/// `s` as a JSON string.
pub fn quoted(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c if u32::from(c) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// A list of JSON values.
fn list(items: impl IntoIterator<Item = String>) -> String {
    format!("[{}]", items.into_iter().collect::<Vec<_>>().join(","))
}

/// The JSON of the rule state's kind.
fn state_kind(state: &RuleState) -> &'static str {
    match state {
        RuleState::Matches => "matches",
        RuleState::MatchesNothing => "matches-nothing",
        RuleState::Shadowed(_) => "shadowed",
        RuleState::NeedsUdev => "needs-udev",
        RuleState::Error(_) => "error",
    }
}

/// The flow as `vtium config flow --json` prints it: one object whose
/// `version` is 1, with the draft's state, so a script can rely on its
/// fields. `problems` in the draft is the count the state line gives, and
/// the top-level `problems` lists every line the check printed. Rules and
/// the devices' `rule` are numbered from 1, as the commands take them.
/// `frits` lists the draft's font set changes, `frits` here, and
/// `schemes` its color scheme changes, `schemes` here, each by its name
/// with `add`, `replace` or `remove`.
///
/// References:
/// - ADR-1403 D8, "A draft's font set changes": `flow --json` lists the changes under `"frits"`, and the color scheme changes under `"schemes"`.
pub fn json(
    flow: &Flow,
    name: &str,
    state: &crate::drafts::State,
    checked: &crate::drafts::Checked,
    missing: &[String],
    (frits, schemes): (
        &[crate::drafts::FritChange],
        &[crate::schemes::SchemeChange],
    ),
) -> String {
    let problems = &checked.problems;
    let device = |d: &Device| {
        format!(
            "{{\"name\":{},\"detail\":{},\"keys\":{},\"found\":{},\"rule\":{}}}",
            quoted(&d.name),
            quoted(&d.detail),
            list(d.keys.iter().map(|k| quoted(k))),
            d.found,
            d.rule
                .map_or_else(|| "null".to_owned(), |r| r.saturating_add(1).to_string())
        )
    };
    let rules = flow.rules.iter().enumerate().map(|(i, r)| {
        format!(
            "{{\"number\":{},\"line\":{},\"kind\":{},\"selector\":{},\"target\":{},\"state\":{},\"words\":{}}}",
            i.saturating_add(1),
            r.line,
            quoted(match r.kind {
                Kind::Display => "display",
                Kind::Input => "input",
            }),
            quoted(&r.selector),
            quoted(&r.target),
            quoted(state_kind(&r.state)),
            quoted(&state_words(flow, r))
        )
    });
    let heads = flow.heads.iter().map(|h| {
        format!(
            "{{\"name\":{},\"consoles\":{},\"look\":{},\"keys\":{}}}",
            quoted(&h.name),
            h.consoles,
            quoted(&h.look),
            list(h.keys.iter().map(|(k, v)| format!(
                "{{\"key\":{},\"value\":{}}}",
                quoted(k),
                quoted(v)
            )))
        )
    });
    let looks = flow.looks.iter().enumerate().map(|(i, l)| {
        format!(
            "{{\"name\":{},\"frit\":{},\"points\":{},\"used\":{},\"problem\":{}}}",
            quoted(&l.name),
            quoted(&l.frit),
            l.points,
            flow.used(i),
            l.problem
                .as_deref()
                .map_or_else(|| "null".to_owned(), quoted)
        )
    });
    let base = list(
        flow.base
            .set
            .iter()
            .map(|(k, v)| format!("{{\"key\":{},\"value\":{}}}", quoted(k), quoted(v))),
    );
    let change = |name: &str, edit: crate::drafts::FritEdit| {
        format!(
            "{{\"name\":{},\"change\":{}}}",
            quoted(name),
            quoted(edit.word())
        )
    };
    let frits = frits.iter().map(|f| change(&f.name, f.edit()));
    let schemes = schemes.iter().map(|s| change(&s.name, s.edit()));
    let (added, removed) = state.counts();
    format!(
        "{{\"version\":1,\"draft\":{{\"name\":{},\"state\":{},\"added\":{added},\"removed\":{removed},\"problems\":{}}},\"policy\":{},\"base\":{{\"set\":{base},\"defaults\":{}}},\"displays\":{},\"rules\":{},\"heads\":{},\"looks\":{},\"frits\":{},\"schemes\":{},\"inputs\":{},\"problems\":{},\"missing\":{}}}\n",
        quoted(name),
        quoted(state.kind()),
        checked.count(),
        quoted(&flow.policy),
        flow.base.defaults,
        list(flow.displays.iter().map(device)),
        list(rules),
        list(heads),
        list(looks),
        list(frits),
        list(schemes),
        list(flow.inputs.iter().map(device)),
        list(problems.iter().map(|p| quoted(p))),
        list(missing.iter().map(|m| quoted(m))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use vtium_settings::{Class, Edid};

    fn monitor(connector: &str, serial: &str) -> Identity {
        let mut id = Identity::display();
        id.connector = Some(connector.to_owned());
        id.edid = Some(Edid {
            maker: "AAA".to_owned(),
            product: 1,
            serial: serial.to_owned(),
        });
        id
    }

    fn keyboard(name: &str) -> Identity {
        let mut id = Identity::input().with_class(Class::Keyboard);
        id.name = Some(name.to_owned());
        id
    }

    const DESK: &str = "font-size=12\nmouse\nversion = 1\n[look big]\nfont-name = monoid\nfont-size = 14\n[look spare]\n[head desk]\nlook = big\n[rules]\ndisplay edid:AAA:0x0001:LARGE -> desk\ndisplay * -> desk\ninput serial:046d:c31c:X -> desk\ninput class:keyboard -> roaming\n";

    #[test]
    fn devices_are_placed_by_their_first_rule_and_a_missing_one_stays() {
        let present = Present {
            devices: vec![monitor("DP-8", "LARGE"), keyboard("Keyboard A")],
            udev: true,
        };
        let flow = build(DESK, &present, None);
        assert_eq!(
            flow.displays,
            [Device {
                name: "DP-8".to_owned(),
                detail: "LARGE".to_owned(),
                keys: vec!["edid:AAA:0x0001:LARGE".to_owned()],
                found: true,
                rule: Some(0),
            }]
        );
        assert_eq!(
            flow.inputs,
            [
                Device {
                    name: "Keyboard A".to_owned(),
                    detail: "keyboard".to_owned(),
                    keys: vec!["class:keyboard".to_owned()],
                    found: true,
                    rule: Some(3),
                },
                Device {
                    name: "046d:c31c:X".to_owned(),
                    detail: String::new(),
                    keys: vec!["serial:046d:c31c:X".to_owned()],
                    found: false,
                    rule: Some(2),
                },
            ]
        );
        let states: Vec<&RuleState> = flow.rules.iter().map(|r| &r.state).collect();
        assert_eq!(
            states,
            [
                &RuleState::Matches,
                &RuleState::MatchesNothing,
                &RuleState::MatchesNothing,
                &RuleState::Matches
            ]
        );
        assert_eq!(
            flow.base.set,
            [
                ("font-size".to_owned(), "12".to_owned()),
                ("mouse".to_owned(), String::new())
            ]
        );
    }

    /// A monitor on a card with a path, which offers an EDID, a connector
    /// and a card key.
    fn carded(connector: &str, serial: &str) -> Identity {
        let mut id = monitor(connector, serial);
        id.card = Some("pci-0000:00:02.0".to_owned());
        id
    }

    /// A USB keyboard that offers every input key but `bluetooth:`, with a
    /// serial no rule of [`DESK`] names.
    fn usb_keyboard() -> Identity {
        let mut id = keyboard("Keyboard B");
        id.path = Some("pci-0000:00:14.0-usb-0:3:1.0".to_owned());
        id.serial = Some(vtium_settings::UsbSerial {
            vendor: 0x046d,
            product: 0xc31c,
            serial: "Y".to_owned(),
        });
        id.id = Some((0x046d, 0xc31c));
        id
    }

    /// The lines `text` prints under the device whose line starts with
    /// `name`, each without its indent.
    fn under<'a>(text: &'a str, name: &str) -> Vec<&'a str> {
        let head = format!("  {name} ");
        text.lines()
            .skip_while(|l| !l.starts_with(&head))
            .skip(1)
            .take_while(|l| l.starts_with("    "))
            .map(str::trim)
            .collect()
    }

    #[test]
    fn flow_prints_each_connected_device_s_match_keys_under_it_strongest_first() {
        let present = Present {
            devices: vec![carded("DP-8", "LARGE"), usb_keyboard()],
            udev: true,
        };
        let flow = build(DESK, &present, None);
        let printed = text(&flow, "draft desk", &[]);
        assert_eq!(
            under(&printed, "DP-8"),
            [
                "edid:AAA:0x0001:LARGE",
                "connector:pci-0000:00:02.0/DP-8",
                "card:pci-0000:00:02.0"
            ],
            "{printed}"
        );
        assert_eq!(
            under(&printed, "Keyboard B"),
            [
                "path:pci-0000:00:14.0-usb-0:3:1.0",
                "serial:046d:c31c:Y",
                "id:046d:c31c",
                "class:keyboard"
            ],
            "{printed}"
        );
        // the keyboard a rule names and nothing connects offers no key of
        // its own, so flow prints none under it
        assert_eq!(under(&printed, "046d:c31c:X"), [] as [&str; 0], "{printed}");
        // the device's line comes before its keys, and the rules after them
        let display = printed.find("  DP-8 (LARGE) ").unwrap_or(usize::MAX);
        let key = printed.find("    edid:").unwrap_or(0);
        let rules = printed.find(crate::words::DISPLAY_RULES).unwrap_or(0);
        assert!(display < key && key < rules, "{printed}");
    }

    /// Each key flow prints is one `vtium config rule add` takes as it is,
    /// and the rule it makes places the device the key came from.
    #[test]
    fn each_key_flow_prints_makes_a_rule_that_places_its_own_device() {
        let devices = vec![carded("DP-8", "LARGE"), usb_keyboard()];
        let present = Present {
            devices: devices.clone(),
            udev: true,
        };
        let printed = text(&build(DESK, &present, None), "draft desk", &[]);
        let mut tried = 0;
        for (name, kind) in [("DP-8", "display"), ("Keyboard B", "input")] {
            for key in under(&printed, name) {
                let rule = format!("{kind} {key} -> desk");
                let added = crate::ops::rule_add(DESK, &rule, Some(1));
                assert!(added.is_ok(), "rule add refuses {rule:?}");
                let flow = build(&added.unwrap_or_default(), &present, None);
                let device = flow
                    .displays
                    .iter()
                    .chain(&flow.inputs)
                    .find(|d| d.name == name);
                assert_eq!(device.and_then(|d| d.rule), Some(0), "{rule}");
                assert_eq!(flow.rules.first().map(|r| r.selector.as_str()), Some(key));
                tried += 1;
            }
        }
        assert_eq!(tried, 7, "every key of both devices was tried");
    }

    /// A display whose EDID has no serial, as tier 3's guest's has, offers
    /// no `edid:` key, which a rule cannot hold: flow prints its connector
    /// first, `rule add` places the display by it, and `rule add` refuses
    /// the EDID form with a message that names the connector key.
    #[test]
    fn a_display_whose_edid_has_no_serial_is_placed_by_its_connector() {
        let present = Present {
            devices: vec![carded("Virtual-1", "")],
            udev: false,
        };
        let flow = build(DESK, &present, None);
        assert_eq!(
            flow.displays.first().map(|d| d.keys.clone()),
            Some(vec![
                "connector:pci-0000:00:02.0/Virtual-1".to_owned(),
                "card:pci-0000:00:02.0".to_owned(),
            ])
        );
        let printed = text(&flow, "draft desk", &[]);
        assert_eq!(
            under(&printed, "Virtual-1").first().copied(),
            Some("connector:pci-0000:00:02.0/Virtual-1"),
            "{printed}"
        );
        let rule = "display connector:pci-0000:00:02.0/Virtual-1 -> desk";
        let added = crate::ops::rule_add(DESK, rule, Some(1));
        assert!(added.is_ok(), "rule add refuses {rule:?}");
        let placed = build(&added.unwrap_or_default(), &present, None);
        assert_eq!(placed.displays.first().and_then(|d| d.rule), Some(0));
        let refused = crate::ops::rule_add(DESK, "display edid:AAA:0x0001: -> desk", Some(1));
        let said = refused
            .err()
            .map(|e| e.text().to_owned())
            .unwrap_or_default();
        assert!(said.contains("`connector:CARD/CONNECTOR`"), "{said}");
    }

    /// A key that a rule cannot hold, here an EDID serial with a space,
    /// stays in the device's keys for `flow --json` and the Flow view, and
    /// flow's text leaves it out.
    #[test]
    fn flow_leaves_out_a_key_a_rule_cannot_hold() {
        let present = Present {
            devices: vec![carded("DP-8", "LARGE 2")],
            udev: true,
        };
        let flow = build(DESK, &present, None);
        assert_eq!(
            flow.displays.first().map(|d| d.keys.clone()),
            Some(vec![
                "edid:AAA:0x0001:LARGE 2".to_owned(),
                "connector:pci-0000:00:02.0/DP-8".to_owned(),
                "card:pci-0000:00:02.0".to_owned(),
            ])
        );
        let printed = text(&flow, "draft desk", &[]);
        assert_eq!(
            under(&printed, "DP-8"),
            ["connector:pci-0000:00:02.0/DP-8", "card:pci-0000:00:02.0"],
            "{printed}"
        );
    }
}
