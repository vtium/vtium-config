//! vtium-config's commands as one tree, compiled in beside the TUI's
//! interface tree and key table. The root is vtium-config itself, and each
//! node is a word a person types after it: `library`, then `take`, then
//! `look`. The command line walks the tree word by word to find the
//! command it runs, and the help, the man page and the Help tab read each
//! node's words from it.
//!
//! The tree is `ADR-1407-commands.tsv`, one row a node, and each node's own
//! options are the rows of `ADR-1407-options.tsv` that name it. The test
//! `the_compiled_tables_match_the_tsvs` in `tests/contract.rs` compiles both
//! into `text.rs` with ADR-1403's two tables.
//!
//! Each node has words of its own: a summary, a detail and an example, and
//! a line of what each of its arguments and options is. A node also names
//! related nodes, which its card lists under See also, and an option may
//! pick a usage form of its own, as `set --unset KEY` does.
//!
//! References:
//! - ADR-1407 D1: the command tree is a third table of the TUI's contract,
//!   compiled into the same module, and dispatch walks it word by word.

use super::text;

/// A node of the command tree: a word a person types, or the root.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommandNode {
    /// The node's id: its words after `vtium-config`, joined by dots, as
    /// `library.take.look`; `vtium-config` for the root.
    pub id: &'static str,
    /// The parent node's id, or `-` for the root.
    pub parent: &'static str,
    /// The word a person types for the node, as `look`.
    pub word: &'static str,
    /// The group a top command is listed in, as `your-draft`; `-` below
    /// the top.
    pub group: &'static str,
    /// What the node does, in one line.
    pub summary: &'static str,
    /// What the node does, its arguments and its options, in whole
    /// sentences; empty for the root, whose card lists the commands
    /// instead.
    pub detail: &'static str,
    /// One command line that uses the node; empty for the root.
    pub example: &'static str,
    /// The arguments the node takes after its words, in order.
    pub args: &'static [CommandArg],
    /// The options of the node's own, in the options table's order.
    pub options: &'static [CommandOption],
    /// The ids of the related nodes the card lists under See also, in
    /// the table's order.
    pub see: &'static [&'static str],
    /// Each child, as its index in [`commands`], in the table's order.
    pub(super) children: &'static [u16],
}

/// An argument a command takes after its words, such as the `NAME` of
/// `library take look NAME`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommandArg {
    /// The argument's placeholder, as `NAME`.
    pub name: &'static str,
    /// What kind of value it takes, as `look` or `file`, which says where
    /// its values come from.
    pub kind: &'static str,
    /// The argument may be left out.
    pub optional: bool,
    /// The argument may be given more than once.
    pub repeats: bool,
    /// What the argument is, in one line, as the card's Arguments list
    /// says beside its name.
    pub means: &'static str,
}

/// An option of one command, such as `--json` of `flow`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommandOption {
    /// The option, as `--look`.
    pub name: &'static str,
    /// The placeholder of its value, as `L`, or `-` for an option that
    /// takes none.
    pub value: &'static str,
    /// What kind of value it takes, or `-`.
    pub kind: &'static str,
    /// The usage form the option belongs to: `-` for the node's first
    /// form, `own` for an option that picks a form of its own because it
    /// changes what the command does, as `--unset` of `set` does, or the
    /// name of such an option, for one that goes only with its form, as
    /// `--yes` goes with `restore --default`.
    pub form: &'static str,
    /// What the option does, in one line.
    pub means: &'static str,
}

impl CommandNode {
    /// The node's children, in the table's order.
    pub fn children(&self) -> impl Iterator<Item = &'static CommandNode> + '_ {
        self.children
            .iter()
            .filter_map(|&i| text::COMMANDS.get(usize::from(i)))
    }

    /// The child a person names with `word`.
    pub fn child(&self, word: &str) -> Option<&'static CommandNode> {
        self.children().find(|c| c.word == word)
    }

    /// Whether the node has no children, so that it names one command
    /// that runs.
    pub fn is_leaf(&self) -> bool {
        self.children.is_empty()
    }

    /// The related nodes the card lists under See also.
    pub fn see_also(&self) -> impl Iterator<Item = &'static CommandNode> + '_ {
        self.see.iter().filter_map(|id| command(id))
    }

    /// The node's parent, or none for the root.
    pub fn up(&self) -> Option<&'static CommandNode> {
        command(self.parent)
    }

    /// The words a person types for the node after `vtium-config`, as
    /// `library take look`; empty for the root.
    pub fn path(&self) -> String {
        if self.parent == "-" {
            String::new()
        } else {
            self.id.replace('.', " ")
        }
    }
}

/// Every node of the command tree, the root first, each before its
/// children.
pub fn commands() -> &'static [CommandNode] {
    text::COMMANDS
}

/// The node with the id `id`.
pub fn command(id: &str) -> Option<&'static CommandNode> {
    text::COMMANDS.iter().find(|n| n.id == id)
}

/// The root, vtium-config itself, whose children are the top commands.
pub fn command_root() -> Option<&'static CommandNode> {
    text::COMMANDS.first()
}

/// Walks the tree from the root along `words` while each word names a
/// child of the node reached so far, and returns the last node reached
/// with how many of the words named nodes. The words after those are the
/// command's arguments and options. The walk stops at a leaf, so an
/// argument that happens to be a command's word, as the look named `look`
/// in `library take look look`, stays an argument.
pub fn walk<S: AsRef<str>>(words: &[S]) -> Option<(&'static CommandNode, usize)> {
    let mut node = command_root()?;
    let mut taken = 0;
    for word in words {
        if node.is_leaf() {
            break;
        }
        match node.child(word.as_ref()) {
            Some(child) => {
                node = child;
                taken += 1;
            }
            None => break,
        }
    }
    Some((node, taken))
}
