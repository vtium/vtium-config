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

use crate::Stamp;
use crate::roff::{Writer, synopsis};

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
/// node before its commands: its path, its usage lines, its summary, and
/// its own detail, arguments, options and example. The commands a person
/// does not type, `apply` and `activate-shipped`, are here too.
fn commands(w: &mut Writer) {
    for node in card::nodes() {
        w.subsection(&node.path());
        let usage: Vec<String> = card::usage(node).iter().map(|l| l.join(" ")).collect();
        w.synopsis(usage.iter().map(String::as_str));
        w.paragraph(&card::sentence(card::summary(node)));
        if !node.detail.is_empty() {
            w.paragraph(node.detail);
        }
        if node.is_leaf() {
            for a in node.args {
                w.item(&synopsis(&card::argument(a)), [card::kind_means(a.kind)]);
            }
            for o in node.options {
                let means = (!o.means.is_empty()).then_some(o.means);
                w.item(&synopsis(&card::option(o)), means);
            }
        }
        if !node.example.is_empty() {
            w.paragraph("For example:");
            w.example([node.example]);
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
