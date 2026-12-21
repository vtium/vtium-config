//! The help: the card of each node of the command tree, which
//! `vtium-config library take look help` and the other ways of asking
//! print ([`card`]), and the lists the cards, vtium-config(1) and the Help
//! tab share. Each command's words are written once, on its node of the
//! command tree that vtium-config-widgets' contract compiles in, and
//! [`tree`] binds each node to the function that runs it. The options
//! come from the parser's own table, [`crate::options::VALUE_OPTIONS`],
//! and the exit statuses from [`EXIT_STATUS`]. vtium-config(1), the man
//! page that tools/man generates, reads the same tree and lists.
//!
//! References:
//! - ADR-1407 D1: the command tree holds each command's words, and the
//!   help, the man page and the Help tab read them from it.

use vtium_config_widgets::contract;

use crate::banner;

pub mod card;
pub mod tree;
pub mod words;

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
    Undo,
    Redo,
    Rule,
    Head,
    Route,
    Label,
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
    CopyFrit,
    RenameFrit,
    EditFrit,
    Scheme,
    Activate,
    Deactivate,
    Active,
    Preview,
    Apply,
    Report,
    ActivateShipped,
    Completion,
    Complete,
}

impl Command {
    /// Every command, in the order of the command tree's top nodes.
    /// `update` comes last: the old TUI's screen for a terminal that is too
    /// small lists the commands in this order, as far as its rows reach,
    /// and its snapshots stay as they are until the rebuilt TUI replaces it.
    pub const ALL: [Command; 38] = [
        Command::Flow,
        Command::Diff,
        Command::Install,
        Command::Get,
        Command::Set,
        Command::Revert,
        Command::New,
        Command::Undo,
        Command::Redo,
        Command::Rule,
        Command::Head,
        Command::Route,
        Command::Label,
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
        Command::CopyFrit,
        Command::RenameFrit,
        Command::EditFrit,
        Command::Scheme,
        Command::Activate,
        Command::Deactivate,
        Command::Active,
        Command::Preview,
        Command::Apply,
        Command::Report,
        Command::Update,
        Command::ActivateShipped,
        Command::Completion,
        Command::Complete,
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
            Command::Undo => "undo",
            Command::Redo => "redo",
            Command::Rule => "rule",
            Command::Head => "display-group",
            Command::Route => "route",
            Command::Label => "label",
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
            Command::CopyFrit => "copy-frit",
            Command::RenameFrit => "rename-frit",
            Command::EditFrit => "edit-frit",
            Command::Scheme => "scheme",
            Command::Preview => "preview",
            Command::Apply => "apply",
            Command::Report => "report",
            Command::ActivateShipped => "activate-shipped",
            Command::Completion => "completion",
            Command::Complete => "complete",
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
                | Command::Undo
                | Command::Redo
                | Command::Rule
                | Command::Head
                | Command::Route
                | Command::Label
                | Command::Look
                | Command::Draft
                | Command::History
                | Command::Restore
                | Command::Library
                | Command::Edit
                | Command::CopyFrit
                | Command::RenameFrit
                | Command::EditFrit
                | Command::Scheme
        )
    }

    /// The command a command-line word names.
    pub fn from_name(word: &str) -> Option<Command> {
        Command::ALL.into_iter().find(|c| c.name() == word)
    }

    /// The command tree's node of the command.
    pub fn node(self) -> Option<&'static contract::CommandNode> {
        contract::command(self.name())
    }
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

/// The options that ask for help, which the parser reads apart from
/// [`crate::options::VALUE_OPTIONS`], as the options topic lists them.
pub const HELP_OPTIONS: &str = "--help, -h";

/// The option that prints the version.
pub const VERSION_OPTION: &str = "--version";

/// Writes the banner, `help about`: vtium-config's name, version and logo,
/// styled as far as the terminal on standard output allows.
/// Only a native console can run the optional preview before the banner.
pub fn about(out: &mut dyn std::io::Write, preview: impl FnOnce(&mut dyn std::io::Write)) {
    let env = vtium_config_terminal::env::Env::current();
    banner::about_with(
        out,
        || vtium_config_terminal::probe::probe(&env).level,
        preview,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each command is a top node of the command tree, in the same order.
    #[test]
    fn every_command_is_a_top_node_of_the_tree() {
        let top: Vec<&str> = contract::command_root()
            .into_iter()
            .flat_map(|r| r.children())
            .map(|n| n.word)
            .collect();
        let all: Vec<&str> = Command::ALL.into_iter().map(Command::name).collect();
        assert_eq!(top, all);
        for c in Command::ALL {
            assert!(c.node().is_some(), "{c:?}");
            assert_eq!(Command::from_name(c.name()), Some(c));
        }
    }
}
