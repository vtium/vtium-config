//! The help text: the usage `--help` prints, and the help `--help TOPIC`
//! prints for one command. Each command's text is written once, in
//! `TOPICS`, and both read it. The options come from the parser's own
//! table, [`crate::options::VALUE_OPTIONS`], and the exit statuses from
//! [`EXIT_STATUS`]. vtium-config(1), the man page that tools/man
//! generates, reads the same lists.

use crate::banner;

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

/// The commands: the one list that the dispatch in `cli.rs`, the usage and
/// `--help COMMAND` all read, so that a command cannot exist without a
/// help topic (a test checks each has one).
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
    /// Every command, in the order the usage lists them.
    /// `update` comes last for now: the old TUI's screen for a terminal
    /// that is too small lists the commands in this order, as far as its
    /// rows reach, and its snapshots stay as they are until the rebuilt
    /// TUI replaces it.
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
}

const fn form(synopsis: &'static str, does: &'static str) -> Form {
    Form { synopsis, does }
}

const TOPICS: &[Topic] = &[
    Topic {
        command: Command::Flow,
        forms: &[form(words::FLOW_FORM, words::FLOW_DOES)],
        detail: words::FLOW_DETAIL,
        example: words::FLOW_EXAMPLE,
    },
    Topic {
        command: Command::Diff,
        forms: &[form(words::DIFF_FORM, words::DIFF_DOES)],
        detail: words::DIFF_DETAIL,
        example: words::DIFF_EXAMPLE,
    },
    Topic {
        command: Command::Install,
        forms: &[form(words::INSTALL_FORM, words::INSTALL_DOES)],
        detail: words::INSTALL_DETAIL,
        example: words::INSTALL_EXAMPLE,
    },
    Topic {
        command: Command::Update,
        forms: &[form(words::UPDATE_FORM, words::UPDATE_DOES)],
        detail: words::UPDATE_DETAIL,
        example: words::UPDATE_EXAMPLE,
    },
    Topic {
        command: Command::Get,
        forms: &[form(words::GET_FORM, words::GET_DOES)],
        detail: words::GET_DETAIL,
        example: words::GET_EXAMPLE,
    },
    Topic {
        command: Command::Set,
        forms: &[
            form(words::SET_FORM, words::SET_DOES),
            form(words::SET_UNSET_FORM, words::SET_UNSET_DOES),
        ],
        detail: words::SET_DETAIL,
        example: words::SET_EXAMPLE,
    },
    Topic {
        command: Command::Revert,
        forms: &[form(words::REVERT_FORM, words::REVERT_DOES)],
        detail: words::REVERT_DETAIL,
        example: words::REVERT_EXAMPLE,
    },
    Topic {
        command: Command::New,
        forms: &[form(words::NEW_FORM, words::NEW_DOES)],
        detail: words::NEW_DETAIL,
        example: words::NEW_EXAMPLE,
    },
    Topic {
        command: Command::Rule,
        forms: &[
            form(words::RULE_ADD_FORM, words::RULE_ADD_DOES),
            form(words::RULE_SET_FORM, words::RULE_SET_DOES),
            form(words::RULE_SET_PARTS_FORM, words::RULE_SET_PARTS_DOES),
            form(words::RULE_MOVE_FORM, words::RULE_MOVE_DOES),
            form(words::RULE_RM_FORM, words::RULE_RM_DOES),
        ],
        detail: words::RULE_DETAIL,
        example: words::RULE_EXAMPLE,
    },
    Topic {
        command: Command::Head,
        forms: &[
            form(words::HEAD_ADD_FORM, words::HEAD_ADD_DOES),
            form(words::HEAD_SET_FORM, words::HEAD_SET_DOES),
            form(words::HEAD_RM_FORM, words::HEAD_RM_DOES),
            form(words::HEAD_ACTIVE_FORM, words::HEAD_ACTIVE_DOES),
        ],
        detail: words::HEAD_DETAIL,
        example: words::HEAD_EXAMPLE,
    },
    Topic {
        command: Command::Look,
        forms: &[
            form(words::LOOK_ADD_FORM, words::LOOK_ADD_DOES),
            form(words::LOOK_SET_FORM, words::LOOK_SET_DOES),
            form(words::LOOK_RM_FORM, words::LOOK_RM_DOES),
        ],
        detail: words::LOOK_DETAIL,
        example: words::LOOK_EXAMPLE,
    },
    Topic {
        command: Command::Draft,
        forms: &[
            form(words::DRAFT_LIST_FORM, words::DRAFT_LIST_DOES),
            form(words::DRAFT_NEW_FORM, words::DRAFT_NEW_DOES),
            form(words::DRAFT_SWITCH_FORM, words::DRAFT_SWITCH_DOES),
            form(words::DRAFT_RENAME_FORM, words::DRAFT_RENAME_DOES),
            form(words::DRAFT_RM_FORM, words::DRAFT_RM_DOES),
        ],
        detail: words::DRAFT_DETAIL,
        example: words::DRAFT_EXAMPLE,
    },
    Topic {
        command: Command::History,
        forms: &[form(words::HISTORY_FORM, words::HISTORY_DOES)],
        detail: words::HISTORY_DETAIL,
        example: words::HISTORY_EXAMPLE,
    },
    Topic {
        command: Command::Restore,
        forms: &[
            form(words::RESTORE_FORM, words::RESTORE_DOES),
            form(words::RESTORE_DEFAULT_FORM, words::RESTORE_DEFAULT_DOES),
        ],
        detail: words::RESTORE_DETAIL,
        example: words::RESTORE_EXAMPLE,
    },
    Topic {
        command: Command::Library,
        forms: &[
            form(words::LIBRARY_LIST_FORM, words::LIBRARY_LIST_DOES),
            form(words::LIBRARY_ADD_FORM, words::LIBRARY_ADD_DOES),
            form(words::LIBRARY_TAKE_FORM, words::LIBRARY_TAKE_DOES),
            form(words::LIBRARY_RM_FORM, words::LIBRARY_RM_DOES),
        ],
        detail: words::LIBRARY_DETAIL,
        example: words::LIBRARY_EXAMPLE,
    },
    Topic {
        command: Command::Edit,
        forms: &[form(words::EDIT_FORM, words::EDIT_DOES)],
        detail: words::EDIT_DETAIL,
        example: words::EDIT_EXAMPLE,
    },
    Topic {
        command: Command::Fonts,
        forms: &[
            form(words::FONTS_FORM, words::FONTS_DOES),
            form(words::FONTS_FILES_FORM, words::FONTS_FILES_DOES),
            form(
                words::FONTS_INSTALL_SYSTEM_FORM,
                words::FONTS_INSTALL_SYSTEM_DOES,
            ),
        ],
        detail: words::FONTS_DETAIL,
        example: words::FONTS_EXAMPLE,
    },
    Topic {
        command: Command::Check,
        forms: &[form(words::CHECK_FORM, words::CHECK_DOES)],
        detail: words::CHECK_DETAIL,
        example: words::CHECK_EXAMPLE,
    },
    Topic {
        command: Command::NewFrit,
        forms: &[
            form(words::NEW_FRIT_FORM, words::NEW_FRIT_DOES),
            form(words::NEW_FRIT_FROM_FORM, words::NEW_FRIT_FROM_DOES),
            form(words::NEW_FRIT_TEMPLATE_FORM, words::NEW_FRIT_TEMPLATE_DOES),
            form(words::NEW_FRIT_ASK_FORM, words::NEW_FRIT_ASK_DOES),
        ],
        detail: words::NEW_FRIT_DETAIL,
        example: words::NEW_FRIT_EXAMPLE,
    },
    Topic {
        command: Command::Tui,
        forms: &[
            form(words::TUI_FORM, words::TUI_DOES),
            form(words::TUI_MACRO_FORM, words::TUI_MACRO_DOES),
            form(words::TUI_MACRO_INPUT_FORM, words::TUI_MACRO_INPUT_DOES),
            form(words::TUI_MACRO_LIVE_FORM, words::TUI_MACRO_LIVE_DOES),
        ],
        detail: words::TUI_DETAIL,
        example: words::TUI_EXAMPLE,
    },
    Topic {
        command: Command::RemoveFrit,
        forms: &[form(words::REMOVE_FRIT_FORM, words::REMOVE_FRIT_DOES)],
        detail: words::REMOVE_FRIT_DETAIL,
        example: words::REMOVE_FRIT_EXAMPLE,
    },
    Topic {
        command: Command::Activate,
        forms: &[
            form(words::ACTIVATE_FORM, words::ACTIVATE_DOES),
            form(words::ACTIVATE_NEEDED_FORM, words::ACTIVATE_NEEDED_DOES),
        ],
        detail: words::ACTIVATE_DETAIL,
        example: words::ACTIVATE_EXAMPLE,
    },
    Topic {
        command: Command::Deactivate,
        forms: &[form(words::DEACTIVATE_FORM, words::DEACTIVATE_DOES)],
        detail: words::DEACTIVATE_DETAIL,
        example: words::DEACTIVATE_EXAMPLE,
    },
    Topic {
        command: Command::Active,
        forms: &[form(words::ACTIVE_FORM, words::ACTIVE_DOES)],
        detail: words::ACTIVE_DETAIL,
        example: words::ACTIVE_EXAMPLE,
    },
    Topic {
        command: Command::Preview,
        forms: &[form(words::PREVIEW_FORM, words::PREVIEW_DOES)],
        detail: words::PREVIEW_DETAIL,
        example: words::PREVIEW_EXAMPLE,
    },
    Topic {
        command: Command::UseFrit,
        forms: &[form(words::USE_FRIT_FORM, words::USE_FRIT_DOES)],
        detail: words::USE_FRIT_DETAIL,
        example: words::USE_FRIT_EXAMPLE,
    },
    Topic {
        command: Command::Apply,
        forms: &[form(words::APPLY_FORM, words::APPLY_DOES)],
        detail: words::APPLY_DETAIL,
        example: words::APPLY_EXAMPLE,
    },
    Topic {
        command: Command::ActivateShipped,
        forms: &[form(
            words::ACTIVATE_SHIPPED_FORM,
            words::ACTIVATE_SHIPPED_DOES,
        )],
        detail: words::ACTIVATE_SHIPPED_DETAIL,
        example: words::ACTIVATE_SHIPPED_EXAMPLE,
    },
    Topic {
        command: Command::Report,
        forms: &[form(words::REPORT_FORM, words::REPORT_DOES)],
        detail: words::REPORT_DETAIL,
        example: words::REPORT_EXAMPLE,
    },
];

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

/// Each command's help, in the order the usage lists them.
pub fn topics() -> impl Iterator<Item = &'static Topic> {
    Command::ALL.into_iter().filter_map(Command::topic)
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
}
