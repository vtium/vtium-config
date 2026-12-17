//! Where the command line's tree meets the code: each leaf of the command
//! tree, bound by its path to the command whose function runs it. The
//! command line walks the tree to a node, and this binding says what runs
//! there. A test checks that every leaf is bound, that no node with
//! children is, and that each command is bound by a leaf.
//!
//! Each function still reads the words after its command's name, its
//! subcommand words included, as it did before the tree, so a command
//! line runs as it always has.
//!
//! References:
//! - ADR-1407 D1, "Where it lives": each node's function is bound in
//!   vtium-config-core, in a match on the node's path that a test checks
//!   covers every leaf.

use super::Command;

/// The command whose function runs the command tree's node `id`, for a
/// leaf of the tree; none for a node with children, or an id the tree
/// lacks.
pub fn runs(id: &str) -> Option<Command> {
    Some(match id {
        "flow" => Command::Flow,
        "diff" => Command::Diff,
        "install" => Command::Install,
        "get" => Command::Get,
        "set" => Command::Set,
        "revert" => Command::Revert,
        "new" => Command::New,
        "undo" => Command::Undo,
        "redo" => Command::Redo,
        "rule.add" | "rule.set" | "rule.move" | "rule.rm" => Command::Rule,
        "display-group.add" | "display-group.set" | "display-group.rm" | "display-group.active" => {
            Command::Head
        }
        "route.add" | "route.set" | "route.rm" | "route.use" => Command::Route,
        "label" => Command::Label,
        "look.add" | "look.set" | "look.copy" | "look.rm" | "look.use" => Command::Look,
        "draft.list" | "draft.new" | "draft.switch" | "draft.rename" | "draft.rm" => Command::Draft,
        "history" => Command::History,
        "restore" => Command::Restore,
        "library.list"
        | "library.add.look"
        | "library.add.display-group"
        | "library.add.rule"
        | "library.take.look"
        | "library.take.display-group"
        | "library.take.rule"
        | "library.rm.look"
        | "library.rm.display-group"
        | "library.rm.rule" => Command::Library,
        "edit" => Command::Edit,
        "fonts" => Command::Fonts,
        "check" => Command::Check,
        "new-frit" => Command::NewFrit,
        "tui" => Command::Tui,
        "remove-frit" => Command::RemoveFrit,
        "copy-frit" => Command::CopyFrit,
        "rename-frit" => Command::RenameFrit,
        "edit-frit" => Command::EditFrit,
        "scheme.add" | "scheme.copy" | "scheme.rename" | "scheme.rm" | "scheme.keep"
        | "scheme.set" => Command::Scheme,
        "activate" => Command::Activate,
        "deactivate" => Command::Deactivate,
        "active" => Command::Active,
        "preview" => Command::Preview,
        "apply" => Command::Apply,
        "report" => Command::Report,
        "update" => Command::Update,
        "activate-shipped" => Command::ActivateShipped,
        "completion" => Command::Completion,
        "complete" => Command::Complete,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use vtium_config_widgets::contract;

    use super::*;

    /// Every leaf of the tree runs a function, and the function is its top
    /// command's; a node with children runs none; and every command is run
    /// by some leaf, so the tree and the commands cover each other.
    ///
    /// References:
    /// - ADR-1407 D1, "The checks": a node with neither children nor a
    ///   function fails.
    #[test]
    fn every_leaf_and_no_other_node_runs_a_function() {
        let mut ran = Vec::new();
        for node in contract::commands() {
            let bound = runs(node.id);
            assert_eq!(node.is_leaf(), bound.is_some(), "{}", node.id);
            if let Some(c) = bound {
                let top = node.id.split('.').next().unwrap_or_default();
                assert_eq!(c.name(), top, "{}", node.id);
                ran.push(c);
            }
        }
        for c in Command::ALL {
            assert!(ran.contains(&c), "no leaf runs {c:?}");
        }
        assert_eq!(runs("library.take"), None);
        assert_eq!(runs("no.such.node"), None);
    }
}
