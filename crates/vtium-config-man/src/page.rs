//! vtium-config(1): the synopsis, the commands, the options and the exit
//! statuses from vtium-config's own lists. The commands are the command
//! tree's nodes, each with the usage, words, arguments and options its
//! help card shows.
//!
//! References:
//! - ADR-1407 D1, "What the tree gives": the man page reads the command
//!   tree.

use vtium_config_core::help::{self, card};
use vtium_config_core::options::VALUE_OPTIONS;
use vtium_man::Stamp;
use vtium_man::roff::{Writer, synopsis};

const TEMPLATE: &str = include_str!("../templates/vtium-config.1.in");

pub fn page(stamp: &Stamp) -> String {
    let mut w = Writer::new(
        "vtium-config",
        1,
        &stamp.date,
        &stamp.source,
        "User Commands",
    );
    w.template(TEMPLATE, &mut |name, w| {
        match name {
            "SYNOPSIS" => w.synopsis([help::SYNOPSIS]),
            "DESCRIPTION" => {
                for paragraph in help::DESCRIPTION {
                    w.paragraph(paragraph);
                }
                w.paragraph(help::words::DRAFTS);
            }
            "COMMANDS" => commands(w),
            "OPTIONS" => options(w),
            "EXIT STATUS" => {
                for (code, means) in help::EXIT_STATUS {
                    w.item(&format!("\\fB{code}\\fR"), [means]);
                }
            }
            _ => return false,
        }
        true
    });
    w.finish()
}

/// Each node of the command tree below the root, in the tree's order, a
/// node before its commands: its path, its usage lines, its summary, its
/// detail, its arguments and options, its example, the keys that do the
/// same in the TUI and its related commands. The commands a person does not type, `apply` and
/// `activate-shipped`, are here too.
fn commands(w: &mut Writer) {
    for node in card::nodes() {
        w.subsection(&node.path());
        let usage: Vec<String> = card::usage(node).iter().map(|l| l.join(" ")).collect();
        w.synopsis(usage.iter().map(String::as_str));
        w.paragraph(&card::sentence(card::summary(node)));
        w.paragraph(node.detail);
        if node.is_leaf() {
            for a in node.args {
                w.item(&synopsis(&card::argument(a)), [a.means]);
            }
            for o in node.options {
                w.item(&synopsis(&card::option(o)), [o.means]);
            }
        }
        w.paragraph("For example:");
        w.example([node.example]);
        if let Some(line) = card::in_the_tui(node) {
            w.paragraph(&line);
        }
        if let Some(line) = card::see_also(node) {
            w.paragraph(&line);
        }
    }
}

/// The options, from the parser's table.
fn options(w: &mut Writer) {
    for o in VALUE_OPTIONS {
        w.item(&synopsis(&format!("{} {}", o.name, o.value)), [o.does]);
    }
    w.item(
        &synopsis(help::HELP_OPTIONS),
        [help::words::HELP_OPTION_DOES],
    );
    w.item(&synopsis(help::VERSION_OPTION), [help::words::VERSION_DOES]);
}
