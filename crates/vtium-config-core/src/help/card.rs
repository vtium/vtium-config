//! The help cards: what `vtium-config library take look help` and every
//! other way of asking for help prints. Each node of the command tree has
//! a card, read from its row of the tree, and every card has the same
//! parts in the same order: the title, which is the node's full path; the
//! summary as a sentence; the usage; the node's commands, or its
//! arguments and options; its detail; an example; the related nodes,
//! under See also; and, for a node with commands, a line that says how to
//! read their cards. A part the node lacks is left out. The root card
//! lists the top commands in the root's groups instead of under one
//! heading.
//!
//! A command that a key of the TUI does too names that key, under In the
//! TUI, from the key table's rows that name the command; F1 and the Help
//! tab name the command in turn through [`command_lines`].
//!
//! A card wraps its text to a width of at most 80 columns, which
//! [`width`] picks, and never starts a pager. The cards here are plain
//! text, the same bytes on a terminal and in a pipe.
//!
//! The topics that are not commands, the global options, the exit
//! statuses and the banner, are [`Topic`]s, which `help options`,
//! `help exit-status` and `help about` print.
//!
//! References:
//! - ADR-1407 D2: the ways to ask for a card, the topics, and the error
//!   for a path that names no node.
//! - ADR-1407 D3: a card's parts and their order, its width, and the root
//!   card's groups.
//! - ADR-1407 D1, "The same operation reads the same in both": the card's
//!   In the TUI line, and the line that names the command in F1 and the
//!   Help tab.

use vtium_config_widgets::contract::{self, CommandArg, CommandNode, CommandOption, Row};

use super::{EXIT_STATUS, words};
use crate::options::VALUE_OPTIONS;

/// The widest a card ever is, in columns.
pub const MAX_WIDTH: usize = 80;

/// The width of a card that goes somewhere other than a terminal, in
/// columns, as a file or a pipe takes it.
pub const PIPE_WIDTH: usize = 78;

/// The narrowest width a card wraps to; a terminal narrower than this
/// gets lines this wide, which the terminal wraps itself.
const MIN_WIDTH: usize = 20;

/// The narrowest column of names in a card's lists, so that a short name
/// such as `NAME` keeps its text three columns away.
const MIN_NAME_COLUMN: usize = 7;

/// The width a card wraps to: the terminal's width up to [`MAX_WIDTH`]
/// when standard output is a terminal of `columns` columns, and
/// [`PIPE_WIDTH`] when it is not a terminal, or the terminal does not say
/// its width.
pub fn width(columns: Option<usize>) -> usize {
    match columns {
        Some(c) if c > 0 => c.clamp(MIN_WIDTH, MAX_WIDTH),
        _ => PIPE_WIDTH,
    }
}

/// The help topics that are not commands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Topic {
    /// The options every command takes before its words.
    Options,
    /// The statuses vtium-config exits with.
    ExitStatus,
    /// vtium-config's name, version and logo: the banner.
    About,
}

impl Topic {
    /// Every topic, in the order the root card names them.
    pub const ALL: [Topic; 3] = [Topic::Options, Topic::ExitStatus, Topic::About];

    /// The word that names the topic after `help`.
    pub const fn word(self) -> &'static str {
        match self {
            Topic::Options => "options",
            Topic::ExitStatus => "exit-status",
            Topic::About => "about",
        }
    }

    /// The topic the word `word` names.
    pub fn from_word(word: &str) -> Option<Topic> {
        Topic::ALL.into_iter().find(|t| t.word() == word)
    }
}

/// What a request for help asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ask {
    /// The card of a node of the command tree.
    Card(&'static CommandNode),
    /// A topic that is not a command.
    Topic(Topic),
    /// Words that name no node: the deepest node they reached, and the
    /// words as far as the first that names nothing.
    NoCommand {
        reached: &'static CommandNode,
        typed: String,
    },
}

/// What help the words `path` after `help` ask for, as `library take
/// look` in `vtium-config help library take look`. No words ask for the
/// root card, and one word that names a topic asks for the topic. Words
/// after a leaf are its arguments, so they still ask for the leaf's card.
pub fn find<S: AsRef<str>>(path: &[S]) -> Option<Ask> {
    if let [one] = path
        && let Some(topic) = Topic::from_word(one.as_ref())
    {
        return Some(Ask::Topic(topic));
    }
    let (node, taken) = contract::walk(path)?;
    if taken == path.len() || node.is_leaf() {
        return Some(Ask::Card(node));
    }
    let typed: Vec<&str> = path.iter().take(taken + 1).map(AsRef::as_ref).collect();
    Some(Ask::NoCommand {
        reached: node,
        typed: typed.join(" "),
    })
}

/// Every node of the command tree below the root, in the tree's order, a
/// node before its commands, as vtium-config(1) lists them.
pub fn nodes() -> impl Iterator<Item = &'static CommandNode> {
    contract::commands().iter().filter(|n| n.parent != "-")
}

/// The summary of `node`, as the lists of commands show it.
pub fn summary(node: &CommandNode) -> &'static str {
    node.summary
}

/// `text` as a sentence: its first letter a capital, and a full stop at
/// its end, as a card's summary line shows the summary.
pub fn sentence(text: &str) -> String {
    let mut chars = text.chars();
    let mut out: String = match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => return String::new(),
    };
    if !out.ends_with('.') {
        out.push('.');
    }
    out
}

/// The node's full path as a person types it, as `vtium-config library
/// take look`; `vtium-config` for the root.
pub fn title(node: &CommandNode) -> String {
    let path = node.path();
    if path.is_empty() {
        node.word.to_owned()
    } else {
        format!("{} {path}", contract::command_root().map_or("", |r| r.word))
    }
}

/// An argument as a usage line writes it: `[NAME]` when it may be left
/// out, `PATH...` when it may be given more than once.
pub fn argument(a: &CommandArg) -> String {
    let base = if a.repeats {
        format!("{}...", a.name)
    } else {
        a.name.to_owned()
    };
    if a.optional {
        format!("[{base}]")
    } else {
        base
    }
}

/// An option with its value, as `--look L`, `--save[=PATH]` or `--json`.
pub fn option(o: &CommandOption) -> String {
    match o.value {
        "-" => o.name.to_owned(),
        v if v.starts_with('[') => format!("{}{v}", o.name),
        v => format!("{} {v}", o.name),
    }
}

/// Each usage line of `node`, as the words it is written in, each line's
/// first words the node's full path. An option with its value is one
/// word, which a line never breaks. A node with children has one line
/// that ends `COMMAND [ARG]...`. A leaf's first line has its arguments and
/// the options of its first form. Each option that picks a form of its
/// own, because it changes what the command does, adds a line with the
/// options that go only with it, in the options table's order.
pub fn usage(node: &CommandNode) -> Vec<Vec<String>> {
    let path: Vec<String> = title(node).split(' ').map(str::to_owned).collect();
    if !node.is_leaf() {
        let mut line = path;
        line.extend(["COMMAND".to_owned(), "[ARG]...".to_owned()]);
        return vec![line];
    }
    let mut first = path.clone();
    first.extend(node.args.iter().map(argument));
    first.extend(
        node.options
            .iter()
            .filter(|o| o.form == "-")
            .map(|o| format!("[{}]", option(o))),
    );
    let mut lines = vec![first];
    for picks in node.options.iter().filter(|o| o.form == "own") {
        let mut line = path.clone();
        line.push(option(picks));
        line.extend(
            node.options
                .iter()
                .filter(|o| o.form == picks.name)
                .map(|o| format!("[{}]", option(o))),
        );
        lines.push(line);
    }
    lines
}

/// Writes the words of a usage line after `lead`, breaking the line
/// before a word that would pass `width`; the later lines start under the
/// first word after the node's path, or further left where a word is too
/// wide for that.
fn usage_line(out: &mut String, lead: &str, words: &[String], path_words: usize, width: usize) {
    let mut line = lead.to_owned();
    let mut indent = lead.chars().count();
    for (i, word) in words.iter().enumerate() {
        let len = line.chars().count();
        let wide = word.chars().count();
        if i > path_words && len + 1 + wide > width {
            out.push_str(line.trim_end());
            out.push('\n');
            // a word too wide for the indent starts further left
            line = " ".repeat(indent.min(width.saturating_sub(wide)));
        } else if i > 0 {
            line.push(' ');
        }
        if i == path_words {
            indent = line.chars().count();
        }
        line.push_str(word);
    }
    out.push_str(&line);
    out.push('\n');
}

/// `text` wrapped into lines of at most `width` columns, the first
/// starting with `first` and the others with `rest`.
fn wrap(out: &mut String, text: &str, first: &str, rest: &str, width: usize) {
    let mut line = first.to_owned();
    let mut empty = true;
    for word in text.split_whitespace() {
        let len = line.chars().count();
        if !empty && len + 1 + word.chars().count() > width {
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
}

/// How wide the column of names is for `entries`: two columns past the
/// widest name, and at least [`MIN_NAME_COLUMN`].
fn name_column(entries: &[(String, &str)]) -> usize {
    let widest = entries
        .iter()
        .map(|(name, _)| name.chars().count())
        .max()
        .unwrap_or(0);
    (widest + 2).max(MIN_NAME_COLUMN)
}

/// Writes a list of names, each with its text beside it in a column, the
/// text wrapped under itself.
fn list(out: &mut String, entries: &[(String, &str)], width: usize) {
    list_at(out, entries, name_column(entries), width);
}

/// Writes a list of names with their text, the names in a column
/// `column` wide.
fn list_at(out: &mut String, entries: &[(String, &str)], column: usize, width: usize) {
    for (name, text) in entries {
        let first = format!("  {name:<column$}");
        if text.is_empty() {
            out.push_str(first.trim_end());
            out.push('\n');
        } else {
            wrap(out, text, &first, &" ".repeat(column + 2), width);
        }
    }
}

/// The words a top command's group is listed under on the root card, for
/// the groups a person types commands from.
fn group_heading(group: &str) -> Option<&'static str> {
    Some(match group {
        "your-draft" => words::GROUP_YOUR_DRAFT,
        "parts" => words::GROUP_PARTS,
        "versions" => words::GROUP_VERSIONS,
        "resources" => words::GROUP_RESOURCES,
        "more" => words::GROUP_MORE,
        _ => return None,
    })
}

/// The groups of the root card, in its order. The group `steps` holds the
/// commands a person does not type, `apply` and `activate-shipped`, which
/// the root card leaves out.
const GROUPS: [&str; 5] = ["your-draft", "parts", "versions", "resources", "more"];

/// The root card's groups, each with its heading and its top commands in
/// the tree's order; the commands a person does not type are in none. The
/// Help tab's Commands lists the same groups.
pub fn groups() -> Vec<(&'static str, Vec<&'static CommandNode>)> {
    let Some(root) = contract::command_root() else {
        return Vec::new();
    };
    GROUPS
        .iter()
        .filter_map(|&g| {
            let heading = group_heading(g)?;
            let nodes: Vec<&'static CommandNode> =
                root.children().filter(|c| c.group == g).collect();
            (!nodes.is_empty()).then_some((heading, nodes))
        })
        .collect()
}

/// The card of `node`, wrapped to `width` columns.
pub fn card(node: &CommandNode, width: usize) -> String {
    let width = width.clamp(MIN_WIDTH, MAX_WIDTH);
    let root = node.parent == "-";
    let mut out = String::new();
    // 1 and 2: the title and the summary
    out.push_str(&title(node));
    out.push('\n');
    let said = summary(node);
    if !said.is_empty() {
        wrap(&mut out, &sentence(said), "", "", width);
    }
    // 3: the usage
    out.push('\n');
    let path_words = title(node).split(' ').count();
    for (i, line) in usage(node).iter().enumerate() {
        let lead = if i == 0 {
            format!("{} ", words::USAGE)
        } else {
            " ".repeat(words::USAGE.chars().count() + 1)
        };
        usage_line(&mut out, &lead, line, path_words, width);
    }
    // 4: the commands
    if root {
        out.push('\n');
        let groups = groups();
        // one column for every group, as the figure's root card aligns them
        let all: Vec<(String, &str)> = groups
            .iter()
            .flat_map(|(_, nodes)| nodes.iter().map(|c| (c.word.to_owned(), summary(c))))
            .collect();
        let column = name_column(&all);
        for (heading, nodes) in groups {
            wrap(&mut out, heading, "", "", width);
            let entries: Vec<(String, &str)> = nodes
                .iter()
                .map(|c| (c.word.to_owned(), summary(c)))
                .collect();
            list_at(&mut out, &entries, column, width);
        }
    } else if !node.is_leaf() {
        out.push('\n');
        out.push_str(words::COMMANDS);
        out.push('\n');
        let entries: Vec<(String, &str)> = node
            .children()
            .map(|c| (c.word.to_owned(), summary(c)))
            .collect();
        list(&mut out, &entries, width);
    }
    // 5: the arguments and options
    if node.is_leaf() && !node.args.is_empty() {
        out.push('\n');
        out.push_str(words::ARGUMENTS);
        out.push('\n');
        let entries: Vec<(String, &str)> =
            node.args.iter().map(|a| (argument(a), a.means)).collect();
        list(&mut out, &entries, width);
    }
    if node.is_leaf() && !node.options.is_empty() {
        out.push('\n');
        out.push_str(words::OPTIONS);
        out.push('\n');
        let entries: Vec<(String, &str)> =
            node.options.iter().map(|o| (option(o), o.means)).collect();
        list(&mut out, &entries, width);
    }
    // 6: the detail
    if !node.detail.is_empty() {
        out.push('\n');
        wrap(&mut out, node.detail, "", "", width);
    }
    // 7: the example
    let example = node.example;
    if !example.is_empty() {
        out.push('\n');
        let line = format!("{} {example}", words::EXAMPLE);
        if line.chars().count() <= width {
            out.push_str(&line);
            out.push('\n');
        } else {
            out.push_str(words::EXAMPLE);
            out.push_str("\n  ");
            out.push_str(example);
            out.push('\n');
        }
    }
    // 8: the keys that do the same in the TUI
    if let Some(line) = in_the_tui(node) {
        out.push('\n');
        wrap(&mut out, &line, "", "  ", width);
    }
    // 9: the related nodes
    if let Some(line) = see_also(node) {
        out.push('\n');
        wrap(&mut out, &line, "", "  ", width);
    }
    // 10: how to read the cards of the node's commands
    if !node.is_leaf() {
        out.push('\n');
        wrap(&mut out, &words::more_cards(&title(node)), "", "", width);
        if root {
            wrap(&mut out, words::THE_REST, "", "", width);
        }
    }
    out
}

/// How a card's In the TUI line names `row`, a row of the key table that
/// names a command: its key in brackets as the action bar writes it, its
/// label and where it acts, as `[Ctrl+S] Save, on any tab`, or, for an
/// item of the File menu, the item's path, as `File › Show changes`. None
/// for a row in a state where no row that names a command acts.
///
/// References:
/// - ADR-1407 D1: the card's line names the key and the screen where the
///   TUI does the same, and a menu item that does what a command does
///   names it as a key does.
pub fn tui_key(row: &Row) -> Option<String> {
    let label = sentence(row.label);
    let label = label.strip_suffix('.').unwrap_or(&label);
    let place = match row.state {
        "layer:menu-file" => return Some(words::file_menu_item(label)),
        "view" => words::ON_ANY_TAB,
        "view:fonts" => words::ON_THE_FONTS_TAB,
        "view:looks" => words::ON_THE_LOOKS_TAB,
        "view:resources" => words::ON_THE_LOOKS_AND_EFFECTS_TABS,
        "layer:settings-section" => words::ON_THE_SETTINGS_TAB,
        "layer:look" => words::IN_A_LOOK_S_CARD,
        "layer:changes" => words::IN_SHOW_CHANGES,
        "layer:save-changed" => words::IN_SAVE_S_REVIEW_WHEN_CHANGED,
        "layer:menu-open" => words::IN_FILE_OPEN,
        "layer:manage" => words::IN_MANAGE_CONFIGURATIONS,
        "layer:new" => words::IN_FILE_NEW,
        "layer:history-version" => words::IN_A_VERSION_FROM_HISTORY,
        _ => return None,
    };
    Some(words::tui_key(row.bar_key, label, place))
}

/// The In the TUI line of `node`: each key or File menu item of the TUI
/// that does what the node does, from the key-table rows that name it, as
/// [`tui_key`] names it, as `In the TUI: [Ctrl+S] Save, on any tab`; none
/// for a node no row names. Two rows that read alike are named once.
pub fn in_the_tui(node: &CommandNode) -> Option<String> {
    let mut keys: Vec<String> = Vec::new();
    for key in contract::rows_naming(node.id)
        .into_iter()
        .filter_map(tui_key)
    {
        if !keys.contains(&key) {
            keys.push(key);
        }
    }
    (!keys.is_empty()).then(|| format!("{} {}", words::IN_THE_TUI, keys.join("; ")))
}

/// The lines F1's list and the Help tab give under a key's meaning, for
/// each of `nodes`, the commands that do what the key does: the command's
/// summary as a sentence, then the line that names it, as `On the command
/// line: vtium-config install`.
///
/// References:
/// - ADR-1407 D1: F1's list of keys and the Help tab show the command's
///   summary under the row's own `means`, and add the line that names it.
pub fn command_lines<'a>(nodes: impl IntoIterator<Item = &'a CommandNode>) -> Vec<String> {
    nodes
        .into_iter()
        .flat_map(|n| [sentence(summary(n)), words::on_the_command_line(&title(n))])
        .collect()
}

/// The See also line of `node`: the related nodes, each by its path
/// without `vtium-config`, as `See also: library list, look set`; none
/// for a node that names none.
pub fn see_also(node: &CommandNode) -> Option<String> {
    let paths: Vec<String> = node.see_also().map(CommandNode::path).collect();
    (!paths.is_empty()).then(|| format!("{} {}", words::SEE_ALSO, paths.join(", ")))
}

/// The text of a topic that is not a command, wrapped to `width`
/// columns. The banner, `about`, is drawn by [`crate::banner`] and has no
/// text here.
pub fn topic(topic: Topic, width: usize) -> Option<String> {
    let width = width.clamp(MIN_WIDTH, MAX_WIDTH);
    let mut out = String::new();
    match topic {
        Topic::Options => {
            out.push_str(words::OPTIONS_TITLE);
            out.push('\n');
            wrap(&mut out, words::OPTIONS_SUMMARY, "", "", width);
            out.push('\n');
            out.push_str(words::OPTIONS);
            out.push('\n');
            let mut entries: Vec<(String, &str)> = VALUE_OPTIONS
                .iter()
                .map(|o| (format!("{} {}", o.name, o.value), o.does))
                .collect();
            entries.push((super::HELP_OPTIONS.to_owned(), words::HELP_OPTION_DOES));
            entries.push((super::VERSION_OPTION.to_owned(), words::VERSION_DOES));
            list(&mut out, &entries, width);
        }
        Topic::ExitStatus => {
            out.push_str(words::EXIT_STATUS_TITLE);
            out.push('\n');
            wrap(&mut out, words::EXIT_STATUS_SUMMARY, "", "", width);
            out.push('\n');
            let entries: Vec<(String, &str)> = EXIT_STATUS
                .iter()
                .map(|(code, means)| (code.to_string(), *means))
                .collect();
            list(&mut out, &entries, width);
        }
        Topic::About => return None,
    }
    Some(out)
}

/// The line that ends a usage error, naming the card of the deepest node
/// the command line's words reached, as `Try vtium-config library take
/// help.`.
pub fn try_line(node: &CommandNode) -> String {
    words::try_card(&title(node))
}

/// What `vtium-config help WORDS` says on standard error when the words
/// name no node: the words, and the commands of the deepest node they
/// reached.
pub fn no_command(reached: &CommandNode, typed: &str) -> String {
    let names: Vec<&str> = reached
        .children()
        .filter(|c| c.group != "steps")
        .map(|c| c.word)
        .collect();
    format!(
        "{}\n{}",
        words::no_command(typed),
        words::commands_of(&title(reached), &names.join(", "))
    )
}
