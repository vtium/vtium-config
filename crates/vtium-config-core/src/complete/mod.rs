//! Shell completion: the words that can come next on a vtium-config
//! command line, which `vtium-config complete -- WORD...` prints, and the
//! scripts for zsh, bash and fish that `vtium-config completion SHELL`
//! prints. A script holds no command name of its own: at each Tab it runs
//! `complete` with the words typed so far and offers what that prints, so
//! the scripts stay right as the command tree changes.
//!
//! [`answer`] walks the command tree along the typed words, as the command
//! line does, and offers what fits at the last word: a node's children,
//! its options, or the values of the argument or option that the word
//! stands for. The values come from where the command that takes them
//! reads them: the current draft, the drafts' folder, the library, the
//! font sets' folder and vtium-settings' key table. A file or a folder is
//! left to the shell's own completion. Reading never writes: where
//! another command would make a draft from the installed vtium.conf, this
//! one reads the installed file, and a file it cannot read gives no
//! words, so a Tab never shows an error.
//!
//! References:
//! - ADR-1407 D8: the three shells, one source for the candidates, what
//!   `complete` offers and never does, and where the scripts go.
//! - ADR-1407 D9: the second name, `vtcfg`, which each script registers.

use std::io::{self, Write};
use std::path::PathBuf;

use vtium_config_widgets::contract::{self, CommandArg, CommandNode};

use crate::options::VALUE_OPTIONS;
use crate::places::Paths;
use crate::store::Store;

pub mod words;

/// The names vtium-config runs under: its own, and the shorter one, a
/// link to it, that the packages install. Each script completes both.
pub const NAMES: [&str; 2] = ["vtium-config", "vtcfg"];

/// The line that asks the shell to complete a file's name itself.
pub const FILE: &str = ":file";

/// The line that asks the shell to complete a folder's name itself.
pub const FOLDER: &str = ":dir";

/// The kinds of value whose words [`answer`] offers, as the command
/// tree's arguments and options name them.
pub const OFFERED: [&str; 13] = [
    "file",
    "dir",
    "key",
    "look",
    "head",
    "rule",
    "draft",
    "frit",
    "library-look",
    "library-head",
    "library-rule",
    "shell",
    "choice",
];

/// The kinds of value a person makes up, such as a new name, a number or
/// a rule's text, for which [`answer`] offers nothing.
pub const MADE_UP: [&str; 7] = [
    "text",
    "number",
    "new-name",
    "cell",
    "rule-text",
    "value",
    "history",
];

/// A shell that vtium-config writes a completion script for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shell {
    Zsh,
    Bash,
    Fish,
}

impl Shell {
    /// Every shell, in the order the help names them.
    pub const ALL: [Shell; 3] = [Shell::Zsh, Shell::Bash, Shell::Fish];

    /// The shell's name, as `vtium-config completion` takes it.
    pub const fn name(self) -> &'static str {
        match self {
            Shell::Zsh => "zsh",
            Shell::Bash => "bash",
            Shell::Fish => "fish",
        }
    }

    /// The shell `name` names.
    pub fn from_name(name: &str) -> Option<Shell> {
        Shell::ALL.into_iter().find(|s| s.name() == name)
    }

    /// The shell that the words after `completion` name, or the usage
    /// error that says why they name none.
    pub fn from_words(words: &[String]) -> Result<Shell, String> {
        match words {
            [one] => Shell::from_name(one).ok_or_else(|| words::no_such_shell(one)),
            _ => Err(words::COMPLETION_TAKES.to_owned()),
        }
    }

    /// The name of the script's file in `crates/vtium-config/completions/`.
    pub const fn file(self) -> &'static str {
        match self {
            Shell::Zsh => "_vtium-config",
            Shell::Bash => "vtium-config.bash",
            Shell::Fish => "vtium-config.fish",
        }
    }

    /// The script, as `vtium-config completion` prints it: the shell's
    /// template with [`NAMES`] and the hidden command's word filled in.
    /// `@NAMES@` stands for all the names on one line, and a line with
    /// `@NAME@` is written once for each name.
    pub fn script(self) -> String {
        let template = match self {
            Shell::Zsh => include_str!("script.zsh"),
            Shell::Bash => include_str!("script.bash"),
            Shell::Fish => include_str!("script.fish"),
        };
        let complete = crate::help::Command::Complete.name();
        let mut out = String::new();
        for line in template.lines() {
            let line = line
                .replace("@NAMES@", &NAMES.join(" "))
                .replace("@COMPLETE@", complete);
            if line.contains("@NAME@") {
                for name in NAMES {
                    out.push_str(&line.replace("@NAME@", name));
                    out.push('\n');
                }
            } else {
                out.push_str(&line);
                out.push('\n');
            }
        }
        out
    }
}

/// A word that can come next, with what it means, which zsh and fish show
/// beside it; empty where there is nothing to say.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub word: String,
    pub about: String,
}

impl Candidate {
    fn new(word: impl Into<String>, about: impl Into<String>) -> Candidate {
        Candidate {
            word: word.into(),
            about: about.into(),
        }
    }
}

/// What can come next at the last word.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    /// These words, in this order.
    Words(Vec<Candidate>),
    /// A file's name, which the shell completes itself.
    File,
    /// A folder's name, which the shell completes itself.
    Folder,
}

impl Answer {
    /// Writes the answer as `complete` prints it: one word a line, with
    /// what it means after a tab when there is something to say, or the
    /// one line [`FILE`] or [`FOLDER`]. A word holding a tab or a line
    /// break, which no shell could offer as one word, is left out.
    pub fn write(&self, out: &mut dyn Write) -> io::Result<()> {
        match self {
            Answer::File => writeln!(out, "{FILE}"),
            Answer::Folder => writeln!(out, "{FOLDER}"),
            Answer::Words(words) => {
                for c in words {
                    if c.word.is_empty() || c.word.contains(['\t', '\n', '\r']) {
                        continue;
                    }
                    let about = c.about.replace(['\t', '\n', '\r'], " ");
                    if about.is_empty() {
                        writeln!(out, "{}", c.word)?;
                    } else {
                        writeln!(out, "{}\t{about}", c.word)?;
                    }
                }
                Ok(())
            }
        }
    }
}

/// Where [`answer`] reads the names it offers.
#[derive(Clone, Debug)]
pub struct Sources {
    /// The store of drafts and the library, or none when this process has
    /// no home to find it in.
    pub store: Option<Store>,
    /// The installed vtium.conf, which stands for the current draft when
    /// the store has none yet.
    pub installed: PathBuf,
    /// The font sets' folder, or none when there is none.
    pub frits: Option<PathBuf>,
}

impl Sources {
    /// The places the command line's options name, with this process's
    /// store.
    pub fn of(paths: &Paths) -> Sources {
        Sources {
            store: Store::system().ok(),
            installed: paths.configdir.join("vtium.conf"),
            frits: paths.frits.clone().ok(),
        }
    }

    /// The current draft's text: the draft the store's settings name, or
    /// the installed vtium.conf, from which the first command that changes
    /// something would make the draft.
    fn draft(&self) -> Option<String> {
        let store = self.store.as_ref()?;
        match store.settings().ok()?.draft {
            Some(name) => match store.read_draft(&name).ok()? {
                Some(text) => Some(text),
                None => self.installed(),
            },
            None => self.installed(),
        }
    }

    fn installed(&self) -> Option<String> {
        crate::places::read_conf(&self.installed).ok().flatten()
    }

    fn library(&self) -> Option<String> {
        let path = self.store.as_ref()?.library_path();
        crate::places::read_conf(&path).ok().flatten()
    }
}

/// What can come next on a command line, given `typed`, the words after
/// the program's name up to and with the word being completed, which is
/// the last and may be empty.
///
/// The words before it walk the command tree as the command line does: an
/// option of [`VALUE_OPTIONS`] anywhere and an option of the node reached
/// take the word after them as their value, a word that names a child of
/// the node reached moves to the child, and any other word is one of the
/// node's arguments. `help` before the command's words leads where the
/// words after it lead. At the last word, an option's value, an option
/// when the word starts with `-`, a child while the node has children and
/// no argument came yet, else the value of the next argument, else the
/// node's options.
pub fn answer(typed: &[String], sources: &Sources) -> Answer {
    let Some(root) = contract::command_root() else {
        return Answer::Words(Vec::new());
    };
    let (current, before) = match typed.split_last() {
        Some((last, before)) => (last.as_str(), before),
        None => ("", typed),
    };
    let mut node = root;
    let mut arguments = 0usize;
    let mut value: Option<Value> = None;
    let mut dashes = false;
    let mut helped = false;
    for word in before {
        if value.take().is_some() {
            continue;
        }
        if !dashes && word == "--" {
            dashes = true;
            continue;
        }
        if !dashes && word.starts_with('-') && word != "-" {
            value = takes_value(node, word);
            continue;
        }
        if arguments == 0 && !node.is_leaf() {
            if node == root && word == "help" && !helped {
                helped = true;
                continue;
            }
            if let Some(child) = node.child(word) {
                node = child;
                continue;
            }
        }
        arguments = arguments.saturating_add(1);
    }
    if let Some(v) = value {
        return of_kind(v.kind, v.choices, sources);
    }
    if !dashes && current.starts_with('-') {
        return options(node, root);
    }
    if arguments == 0 && !node.is_leaf() {
        return Answer::Words(
            node.children()
                .filter(|c| c.group != "steps")
                .map(|c| Candidate::new(c.word, c.summary))
                .collect(),
        );
    }
    match argument(node, arguments) {
        Some(arg) => of_kind(arg.kind, "", sources),
        None => options(node, root),
    }
}

/// What an option's value is: its kind, and its placeholder, which lists
/// the words it takes when they are few, as `yes|no`.
#[derive(Clone, Copy)]
struct Value {
    kind: &'static str,
    choices: &'static str,
}

/// What the word after the option `option` is the value of, at `node`;
/// none when the option takes no value, or takes it only after `=`, as
/// `report --save=PATH` does.
fn takes_value(node: &CommandNode, option: &str) -> Option<Value> {
    if option.contains('=') {
        return None;
    }
    if let Some(o) = VALUE_OPTIONS.iter().find(|o| o.name == option) {
        let kind = if o.value == "DIR" { "dir" } else { "file" };
        return Some(Value { kind, choices: "" });
    }
    let o = node
        .options
        .iter()
        .find(|o| o.name == option && o.value != "-" && !o.value.starts_with("[="))?;
    Some(Value {
        kind: o.kind,
        choices: o.value,
    })
}

/// The argument at position `n` of `node`'s arguments: the last one for
/// any position past it when it repeats.
fn argument(node: &CommandNode, n: usize) -> Option<&'static CommandArg> {
    node.args
        .get(n)
        .or_else(|| node.args.last().filter(|a| a.repeats))
}

/// The options that can come at `node`: its own, and at the root, the
/// options of [`VALUE_OPTIONS`] with `--help` and `--version`.
fn options(node: &CommandNode, root: &CommandNode) -> Answer {
    let mut out: Vec<Candidate> = node
        .options
        .iter()
        .map(|o| Candidate::new(o.name, o.means))
        .collect();
    if node == root {
        out.extend(VALUE_OPTIONS.iter().map(|o| Candidate::new(o.name, o.does)));
        out.push(Candidate::new(
            "--version",
            crate::help::words::VERSION_DOES,
        ));
    }
    out.push(Candidate::new(
        "--help",
        crate::help::words::HELP_OPTION_DOES,
    ));
    Answer::Words(out)
}

/// The words a value of `kind` can be, with `choices`, an option's
/// placeholder, giving the fixed words among them, as `installed|empty|DRAFT`
/// gives `installed` and `empty` beside the drafts.
fn of_kind(kind: &str, choices: &str, sources: &Sources) -> Answer {
    let mut out: Vec<Candidate> = if choices.contains('|') {
        choices
            .split('|')
            .filter(|c| !c.is_empty() && c.chars().all(|ch| ch.is_ascii_lowercase()))
            .map(|c| Candidate::new(c, ""))
            .collect()
    } else {
        Vec::new()
    };
    let named = |names: Vec<String>| names.into_iter().map(|n| Candidate::new(n, ""));
    match kind {
        "file" => return Answer::File,
        "dir" => return Answer::Folder,
        "key" => out.extend(setting_keys()),
        "look" => out.extend(named(looks(sources.draft()))),
        "head" => out.extend(named(heads(sources.draft()))),
        "rule" => out.extend(rules(sources.draft())),
        "library-look" => out.extend(named(looks(sources.library()))),
        "library-head" => out.extend(named(heads(sources.library()))),
        "library-rule" => out.extend(rules(sources.library())),
        "draft" => {
            let drafts = sources.store.as_ref().and_then(|s| s.drafts().ok());
            out.extend(named(drafts.unwrap_or_default()));
        }
        "frit" => {
            let frits = sources.frits.as_deref().map(crate::switch::frit_files);
            out.extend(named(
                frits
                    .unwrap_or_default()
                    .into_iter()
                    .map(|(n, _)| n)
                    .collect(),
            ));
        }
        "shell" => out.extend(Shell::ALL.map(|s| Candidate::new(s.name(), ""))),
        _ => {}
    }
    Answer::Words(out)
}

/// The keys `get` and `set` take, each with the first sentence of what it
/// does.
fn setting_keys() -> Vec<Candidate> {
    let mut out: Vec<Candidate> = vtium_settings::keys::KEYS
        .iter()
        .filter(|k| crate::commands::conf_key(k.name).is_ok())
        .map(|k| {
            let first = k.what.split("\n\n").next().unwrap_or_default();
            Candidate::new(k.name, first)
        })
        .collect();
    out.push(Candidate::new(crate::commands::POLICY, ""));
    out
}

/// The sections of `text` that survive vtium's reading of it, so that a
/// file with an error elsewhere still gives its names.
fn config(text: Option<String>) -> vtium_settings::Config {
    text.and_then(|t| vtium_settings::sections(t.as_bytes()))
        .map(|r| r.parsed.config)
        .unwrap_or_default()
}

fn looks(text: Option<String>) -> Vec<String> {
    config(text).looks.into_iter().map(|l| l.name).collect()
}

fn heads(text: Option<String>) -> Vec<String> {
    config(text).heads.into_iter().map(|h| h.name).collect()
}

/// The rules of `text` by their numbers, as `flow` and `library list`
/// show them, each with its line.
fn rules(text: Option<String>) -> Vec<Candidate> {
    let Some(text) = text else {
        return Vec::new();
    };
    vtium_settings::rule_lines(&text)
        .iter()
        .enumerate()
        .map(|(i, n)| {
            let line = text
                .lines()
                .nth(n.saturating_sub(1))
                .unwrap_or_default()
                .trim();
            Candidate::new(i.saturating_add(1).to_string(), line)
        })
        .collect()
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "a test fails by panicking")]
mod tests;
