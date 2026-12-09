//! The help text: the usage `--help` prints, and the help `--help TOPIC`
//! prints for one command. Each command's words are written once, on its
//! node of the command tree that vtium-config-widgets' contract compiles
//! in, and both read them there; [`tree`] binds each node to the function
//! that runs it. The options come from the parser's own table,
//! [`crate::options::VALUE_OPTIONS`], and the exit statuses from
//! [`EXIT_STATUS`]. vtium-config(1), the man page that tools/man
//! generates, reads the same lists.
//!
//! References:
//! - ADR-1407 D1: the command tree holds each command's words, and the
//!   help, the man page and the Help tab read them from it.

use std::sync::LazyLock;

use vtium_config_widgets::contract;

use crate::banner;

pub mod tree;
pub mod words;

/// One line of a command's usage: how it is written and what it does.
pub struct Form {
    pub synopsis: &'static str,
    pub does: &'static str,
}

/// A command's help.
pub struct Topic {
    pub command: Command,
    pub forms: &'static [Form],
    /// What the command does, its arguments and its options, in whole
    /// sentences.
    pub detail: &'static str,
    pub example: &'static str,
}

/// The top commands, as the functions that run them know them. The
/// command tree in vtium-config-widgets' contract lists them with their
/// words, and a test checks that each is a top node of the tree and each
/// top node one of these.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Flow,
    Diff,
    Install,
    Update,
    Get,
    Set,
    Revert,
    New,
    Rule,
    Head,
    Look,
    Draft,
    History,
    Restore,
    Library,
    Edit,
    Fonts,
    Check,
    NewFrit,
    Tui,
    RemoveFrit,
    Activate,
    Deactivate,
    Active,
    Preview,
    UseFrit,
    Apply,
    Report,
    ActivateShipped,
}

impl Command {
    /// Every command, in the order of the command tree's top nodes.
    /// `update` comes last: the old TUI's screen for a terminal that is too
    /// small lists the commands in this order, as far as its rows reach,
    /// and its snapshots stay as they are until the rebuilt TUI replaces it.
    pub const ALL: [Command; 29] = [
        Command::Flow,
        Command::Diff,
        Command::Install,
        Command::Get,
        Command::Set,
        Command::Revert,
        Command::New,
        Command::Rule,
        Command::Head,
        Command::Look,
        Command::Draft,
        Command::History,
        Command::Restore,
        Command::Library,
        Command::Edit,
        Command::Fonts,
        Command::Check,
        Command::NewFrit,
        Command::Tui,
        Command::RemoveFrit,
        Command::Activate,
        Command::Deactivate,
        Command::Active,
        Command::Preview,
        Command::UseFrit,
        Command::Apply,
        Command::Report,
        Command::Update,
        Command::ActivateShipped,
    ];

    /// The word that runs the command.
    pub const fn name(self) -> &'static str {
        match self {
            Command::Flow => "flow",
            Command::Diff => "diff",
            Command::Install => "install",
            Command::Update => "update",
            Command::Get => "get",
            Command::Set => "set",
            Command::Revert => "revert",
            Command::New => "new",
            Command::Rule => "rule",
            Command::Head => "head",
            Command::Look => "look",
            Command::Activate => "activate",
            Command::Deactivate => "deactivate",
            Command::Active => "active",
            Command::Draft => "draft",
            Command::History => "history",
            Command::Restore => "restore",
            Command::Library => "library",
            Command::Edit => "edit",
            Command::Fonts => "fonts",
            Command::Check => "check",
            Command::NewFrit => "new-frit",
            Command::Tui => "tui",
            Command::RemoveFrit => "remove-frit",
            Command::Preview => "preview",
            Command::UseFrit => "use-frit",
            Command::Apply => "apply",
            Command::Report => "report",
            Command::ActivateShipped => "activate-shipped",
        }
    }

    /// Whether the command is one of the flow's commands, which work on
    /// the draft. `activate`, `deactivate` and `active` work on the draft
    /// too, through [`crate::batch`].
    ///
    /// References:
    /// - ADR-1403 D8: the flow's commands, and the draft they work on.
    pub const fn flow(self) -> bool {
        matches!(
            self,
            Command::Flow
                | Command::Diff
                | Command::Install
                | Command::Update
                | Command::Get
                | Command::Set
                | Command::Revert
                | Command::New
                | Command::Rule
                | Command::Head
                | Command::Look
                | Command::Draft
                | Command::History
                | Command::Restore
                | Command::Library
                | Command::Edit
        )
    }

    /// The command a command-line word names.
    pub fn from_name(word: &str) -> Option<Command> {
        Command::ALL.into_iter().find(|c| c.name() == word)
    }

    fn topic(self) -> Option<&'static Topic> {
        TOPICS.iter().find(|t| t.command == self)
    }

    /// The command tree's node of the command.
    pub fn node(self) -> Option<&'static contract::CommandNode> {
        contract::command(self.name())
    }
}

/// Where a line of the usage takes what it does from.
enum Does {
    /// The summary of the command tree's node with this id.
    Node(&'static str),
    /// What an option of a node of the command tree means: the node's id
    /// and the option.
    Option(&'static str, &'static str),
    /// Words of the usage's own, for a form that is neither a node nor
    /// one option.
    Words(&'static str),
}

const fn n(id: &'static str) -> Does {
    Does::Node(id)
}

const fn o(id: &'static str, option: &'static str) -> Does {
    Does::Option(id, option)
}

/// Each command's forms as the usage lists them: how each is written, and
/// where what it does is read from.
const FORMS: &[(Command, &[(&str, Does)])] = &[
    (Command::Flow, &[(words::FLOW_FORM, n("flow"))]),
    (Command::Diff, &[(words::DIFF_FORM, n("diff"))]),
    (Command::Install, &[(words::INSTALL_FORM, n("install"))]),
    (Command::Update, &[(words::UPDATE_FORM, n("update"))]),
    (Command::Get, &[(words::GET_FORM, n("get"))]),
    (
        Command::Set,
        &[
            (words::SET_FORM, n("set")),
            (words::SET_UNSET_FORM, o("set", "--unset")),
        ],
    ),
    (Command::Revert, &[(words::REVERT_FORM, n("revert"))]),
    (Command::New, &[(words::NEW_FORM, n("new"))]),
    (
        Command::Rule,
        &[
            (words::RULE_ADD_FORM, n("rule.add")),
            (words::RULE_SET_FORM, n("rule.set")),
            (
                words::RULE_SET_PARTS_FORM,
                Does::Words(words::RULE_SET_PARTS_DOES),
            ),
            (words::RULE_MOVE_FORM, n("rule.move")),
            (words::RULE_RM_FORM, n("rule.rm")),
        ],
    ),
    (
        Command::Head,
        &[
            (words::HEAD_ADD_FORM, n("head.add")),
            (words::HEAD_SET_FORM, n("head.set")),
            (words::HEAD_RM_FORM, n("head.rm")),
            (words::HEAD_ACTIVE_FORM, n("head.active")),
        ],
    ),
    (
        Command::Look,
        &[
            (words::LOOK_ADD_FORM, n("look.add")),
            (words::LOOK_SET_FORM, n("look.set")),
            (words::LOOK_RM_FORM, n("look.rm")),
        ],
    ),
    (
        Command::Draft,
        &[
            (words::DRAFT_LIST_FORM, n("draft.list")),
            (words::DRAFT_NEW_FORM, n("draft.new")),
            (words::DRAFT_SWITCH_FORM, n("draft.switch")),
            (words::DRAFT_RENAME_FORM, n("draft.rename")),
            (words::DRAFT_RM_FORM, n("draft.rm")),
        ],
    ),
    (Command::History, &[(words::HISTORY_FORM, n("history"))]),
    (
        Command::Restore,
        &[
            (words::RESTORE_FORM, n("restore")),
            (words::RESTORE_DEFAULT_FORM, o("restore", "--default")),
        ],
    ),
    (
        Command::Library,
        &[
            (words::LIBRARY_LIST_FORM, n("library.list")),
            (words::LIBRARY_ADD_FORM, n("library.add")),
            (words::LIBRARY_TAKE_FORM, n("library.take")),
            (words::LIBRARY_RM_FORM, n("library.rm")),
        ],
    ),
    (Command::Edit, &[(words::EDIT_FORM, n("edit"))]),
    (
        Command::Fonts,
        &[
            (words::FONTS_FORM, n("fonts")),
            (words::FONTS_FILES_FORM, o("fonts", "--files")),
            (
                words::FONTS_INSTALL_SYSTEM_FORM,
                o("fonts", "--install-system"),
            ),
        ],
    ),
    (Command::Check, &[(words::CHECK_FORM, n("check"))]),
    (
        Command::NewFrit,
        &[
            (words::NEW_FRIT_FORM, n("new-frit")),
            (words::NEW_FRIT_FROM_FORM, o("new-frit", "--from")),
            (words::NEW_FRIT_TEMPLATE_FORM, o("new-frit", "--template")),
            (
                words::NEW_FRIT_ASK_FORM,
                Does::Words(words::NEW_FRIT_ASK_DOES),
            ),
        ],
    ),
    (
        Command::Tui,
        &[
            (words::TUI_FORM, n("tui")),
            (words::TUI_MACRO_FORM, o("tui", "--macro")),
            (
                words::TUI_MACRO_INPUT_FORM,
                Does::Words(words::TUI_MACRO_INPUT_DOES),
            ),
            (words::TUI_MACRO_LIVE_FORM, o("tui", "--live")),
        ],
    ),
    (
        Command::RemoveFrit,
        &[(words::REMOVE_FRIT_FORM, n("remove-frit"))],
    ),
    (
        Command::Activate,
        &[
            (words::ACTIVATE_FORM, n("activate")),
            (words::ACTIVATE_NEEDED_FORM, o("activate", "--needed")),
        ],
    ),
    (
        Command::Deactivate,
        &[(words::DEACTIVATE_FORM, n("deactivate"))],
    ),
    (Command::Active, &[(words::ACTIVE_FORM, n("active"))]),
    (Command::Preview, &[(words::PREVIEW_FORM, n("preview"))]),
    (Command::UseFrit, &[(words::USE_FRIT_FORM, n("use-frit"))]),
    (Command::Apply, &[(words::APPLY_FORM, n("apply"))]),
    (
        Command::ActivateShipped,
        &[(words::ACTIVATE_SHIPPED_FORM, n("activate-shipped"))],
    ),
    (Command::Report, &[(words::REPORT_FORM, n("report"))]),
];

/// What a line of the usage does, from the command tree; empty where the
/// tree has no such node or option, which a test refuses.
fn does(does: &Does) -> &'static str {
    match *does {
        Does::Node(id) => contract::command(id).map_or("", |n| n.summary),
        Does::Option(id, option) => contract::command(id)
            .and_then(|n| n.options.iter().find(|o| o.name == option))
            .map_or("", |o| o.means),
        Does::Words(text) => text,
    }
}

/// Each command's help, in the order of the command tree's top nodes,
/// with its forms from [`FORMS`] and its detail and example from its node.
static TOPICS: LazyLock<Vec<Topic>> = LazyLock::new(|| {
    let top = contract::command_root()
        .into_iter()
        .flat_map(|r| r.children());
    top.filter_map(|node| {
        let command = Command::from_name(node.word)?;
        let forms = FORMS
            .iter()
            .find(|(c, _)| *c == command)
            .map_or(&[][..], |(_, forms)| forms);
        let forms: Vec<Form> = forms
            .iter()
            .map(|(synopsis, d)| form(synopsis, does(d)))
            .collect();
        Some(Topic {
            command,
            // built once for the life of the process, as the text it holds
            forms: forms.leak(),
            detail: node.detail,
            example: node.example,
        })
    })
    .collect()
});

const fn form(synopsis: &'static str, does: &'static str) -> Form {
    Form { synopsis, does }
}

/// How vtium-config's command line is written.
pub const SYNOPSIS: &str = "vtium-config [OPTION]... [COMMAND [ARG]...]";

/// What vtium-config is, in paragraphs.
pub const DESCRIPTION: [&str; 2] = [words::SETS_UP, words::NO_COMMAND];

/// The statuses vtium-config exits with, and what each means.
pub const EXIT_STATUS: [(u8, &str); 7] = [
    (0, words::EXIT_DONE),
    (1, words::EXIT_FAILED),
    (2, words::EXIT_WRONG_LINE),
    (3, words::EXIT_CHANGED_SINCE),
    (4, words::EXIT_SUDO_REFUSED),
    (5, words::EXIT_FILE_UNREADABLE),
    (
        vtium_settings::CHECK_MISSING_FONTS,
        words::EXIT_MISSING_FONTS,
    ),
];

/// The options `--help` and `--version`, which the parser reads apart
/// from [`crate::options::VALUE_OPTIONS`].
pub const HELP_OPTIONS: &str = "--help [TOPIC], --version";

/// The widest line of the usage, in columns.
const WIDTH: usize = 78;

/// `text` wrapped into lines of at most [`WIDTH`] columns, the first
/// starting with `first` and the others with `rest`.
fn wrap(text: &str, first: &str, rest: &str) -> String {
    let mut out = String::new();
    let mut line = first.to_owned();
    let mut empty = true;
    for word in text.split_whitespace() {
        if !empty && line.len() + 1 + word.len() > WIDTH {
            out.push_str(&line);
            out.push('\n');
            line = rest.to_owned();
            empty = true;
        }
        if !empty {
            line.push(' ');
        }
        line.push_str(word);
        empty = false;
    }
    out.push_str(&line);
    out.push('\n');
    out
}

/// Each command's help, in the order the usage lists them: the order of
/// the command tree's top nodes.
pub fn topics() -> impl Iterator<Item = &'static Topic> {
    TOPICS.iter()
}

/// Writes one form as a usage line: the synopsis in a column, then what it
/// does, on the next line when the synopsis is too long for the column.
fn line(text: &mut String, f: &Form) {
    if f.synopsis.len() <= 33 {
        text.push_str(&format!("  {:<34} {}\n", f.synopsis, f.does));
    } else {
        text.push_str(&format!("  {}\n  {:<34} {}\n", f.synopsis, "", f.does));
    }
}

/// The usage `--help` and a bare `vtium-config` print.
pub fn usage() -> String {
    let mut text = words::usage(SYNOPSIS);
    text.push_str("\n\n");
    for paragraph in DESCRIPTION {
        text.push_str(paragraph);
        text.push_str("\n\n");
    }
    text.push_str("Commands:\n");
    for topic in topics() {
        for f in topic.forms {
            line(&mut text, f);
        }
    }
    text.push('\n');
    text.push_str(words::ONE_COMMAND);
    text.push_str(&format!("\n  {ABOUT:<34} {}", words::ABOUT_DOES));
    text.push_str("\n\n");
    text.push_str(&wrap(words::DRAFTS, "", ""));
    text.push('\n');
    text.push_str(words::EXIT_STATUS_HEADING);
    text.push('\n');
    for (code, means) in EXIT_STATUS {
        text.push_str(&wrap(means, &format!("  {code}  "), "     "));
    }
    text.push_str("\nOptions:\n");
    for o in crate::options::VALUE_OPTIONS {
        let option = format!("{} {}", o.name, o.value);
        text.push_str(&format!("  {option:<21} {}\n", o.does));
    }
    text.push_str(&format!("  {HELP_OPTIONS}\n"));
    text
}

/// The names `--help` takes, for the message about an unknown one.
fn names() -> String {
    let mut names: Vec<&str> = Command::ALL.into_iter().map(Command::name).collect();
    names.push(ABOUT);
    names.join(", ")
}

/// The `about` topic's name.
pub const ABOUT: &str = "about";

/// What `--help TOPIC` prints: the command's forms, what it does and an
/// example, or the error text for an unknown topic.
pub fn topic(name: &str, out: &mut dyn std::io::Write) -> Result<(), String> {
    if name == ABOUT {
        let env = vtium_config_terminal::env::Env::current();
        banner::about(out, || vtium_config_terminal::probe::probe(&env).level);
        return Ok(());
    }
    let Some(t) = Command::from_name(name).and_then(Command::topic) else {
        return Err(format!(
            "{}\n{}",
            words::no_help(name),
            words::topics(&names())
        ));
    };
    let mut text = String::from("Usage:\n");
    for f in t.forms {
        text.push_str(&format!("  {}\n", words::command_form(f.synopsis)));
    }
    text.push_str(&format!("\n{}\n\n", t.detail));
    text.push_str("Example:\n  ");
    text.push_str(t.example);
    text.push('\n');
    let _ = out.write_all(text.as_bytes());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_command_has_exactly_one_topic_and_a_usage_line() {
        let usage = usage();
        for c in Command::ALL {
            assert_eq!(
                TOPICS.iter().filter(|t| t.command == c).count(),
                1,
                "{c:?} needs one help topic"
            );
            for f in c.topic().map_or(&[][..], |t| t.forms) {
                assert!(usage.contains(&format!("  {}", f.synopsis)), "{c:?}");
            }
            assert_eq!(Command::from_name(c.name()), Some(c));
        }
        assert_eq!(TOPICS.len(), Command::ALL.len());
    }

    /// Each command is a top node of the command tree, in the same order,
    /// and each of its forms reads what it does from the tree: a node's
    /// summary or an option's meaning, never empty.
    #[test]
    fn every_command_and_form_reads_its_words_from_the_tree() {
        let top: Vec<&str> = contract::command_root()
            .into_iter()
            .flat_map(|r| r.children())
            .map(|n| n.word)
            .collect();
        let all: Vec<&str> = Command::ALL.into_iter().map(Command::name).collect();
        assert_eq!(top, all);
        for (c, forms) in FORMS {
            assert!(c.node().is_some(), "{c:?}");
            for (synopsis, d) in *forms {
                assert!(!does(d).is_empty(), "{synopsis}");
            }
        }
        for t in topics() {
            assert!(
                !t.detail.is_empty() && !t.example.is_empty(),
                "{:?}",
                t.command
            );
            assert_eq!(
                t.forms.len(),
                FORMS
                    .iter()
                    .find(|(c, _)| *c == t.command)
                    .map_or(0, |(_, f)| f.len())
            );
        }
    }
}
