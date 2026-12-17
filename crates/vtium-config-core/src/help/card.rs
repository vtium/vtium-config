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
//! [`width`] picks, and never starts a pager. [`card`] gives the plain
//! card, which a pipe gets. [`styled`] gives the same text styled for the
//! terminal's level of support: bold, underlines and the help's colors on
//! a partial terminal, and on a vtium console a double-height title,
//! curly underlines and an italic example too. Only the escape sequences
//! around the text differ, so the text reads the same at every level.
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
//! - ADR-1407 D7: the same text at every level, and what each part of a
//!   card uses at each level.

use std::fmt::Write as _;

use vtium_config_terminal::probe::{Level, Support};
use vtium_config_widgets::color::Style;
use vtium_config_widgets::contract::{self, CommandArg, CommandNode, CommandOption, Row};
use vtium_config_widgets::roles::Role;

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
    /// first word that names no command of it.
    NoCommand {
        reached: &'static CommandNode,
        word: String,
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
    let word = path.get(taken).map_or("", AsRef::as_ref);
    Some(Ask::NoCommand {
        reached: node,
        word: word.to_owned(),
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

/// What a run of a card's text is, which picks how a terminal that takes
/// styling shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    /// Text the card shows as it is: a summary, a detail, a list's text.
    Text,
    /// The card's title, the node's full path.
    Title,
    /// A heading, such as `Usage:`, `Commands:` or a root card's group.
    Heading,
    /// A command's word, in a list of commands or a usage line.
    Command,
    /// A placeholder a person replaces, such as NAME or KEY.
    Placeholder,
    /// An option, such as `--dry-run`.
    Option,
    /// The example's command line.
    Example,
    /// Text of less weight: See also, and the lines that point at other
    /// cards.
    Quiet,
}

/// A word of a card, which a line never breaks, in runs of the parts it
/// is made of: `[--look L]`, an option with its value, is plain, an
/// option, plain, a placeholder and plain.
type Word = Vec<(Part, String)>;

/// How many columns `word` takes.
fn word_width(word: &Word) -> usize {
    word.iter().map(|(_, s)| s.chars().count()).sum()
}

/// The words of `text`, each one run of `part`.
fn words_of(text: &str, part: Part) -> Vec<Word> {
    text.split_whitespace()
        .map(|w| vec![(part, w.to_owned())])
        .collect()
}

/// Splits `token`, a word of a usage line or a list's name, into runs.
/// An option starts with a dash followed by a letter or a second dash, as
/// `--save` in `--save[=PATH]`, where the dash starts the word or follows
/// a character that is neither a letter nor a digit. A placeholder starts
/// with a capital and goes on through letters and digits, as `PATH` or
/// `WxH`. The rest is plain, so the arrow in `KIND MATCH -> TARGET` and
/// the choices in `yes|no` stay plain.
fn classify(token: &str) -> Word {
    let mut word: Word = Vec::new();
    let mut push = |part: Part, c: char| match word.last_mut() {
        Some((p, run)) if *p == part => run.push(c),
        _ => word.push((part, c.to_string())),
    };
    let mut chars = token.chars().peekable();
    let mut before: Option<char> = None;
    let mut run: Option<Part> = None;
    while let Some(c) = chars.next() {
        let starts = !before.is_some_and(char::is_alphanumeric);
        let next = chars.peek().copied();
        run = match run {
            Some(Part::Option) if c.is_ascii_alphanumeric() || c == '-' => run,
            Some(Part::Placeholder) if c.is_ascii_alphanumeric() || c == '_' => run,
            _ if c == '-'
                && starts
                && next.is_some_and(|n| n == '-' || n.is_ascii_alphabetic()) =>
            {
                Some(Part::Option)
            }
            _ if c.is_ascii_uppercase() && starts => Some(Part::Placeholder),
            _ => None,
        };
        push(run.unwrap_or(Part::Text), c);
        before = Some(c);
    }
    word
}

/// A card being written: its text, the bare card, and the part each run
/// of the text is, which [`render`] styles. A run never holds the end of
/// a line.
#[derive(Default)]
struct Out {
    text: String,
    runs: Vec<(std::ops::Range<usize>, Part)>,
}

impl Out {
    /// Writes `s` as `part`, joining the run before it when that run is of
    /// the same part and ends where `s` starts.
    fn put(&mut self, part: Part, s: &str) {
        let start = self.text.len();
        self.text.push_str(s);
        if part == Part::Text || s.is_empty() {
            return;
        }
        match self.runs.last_mut() {
            Some((range, p)) if *p == part && range.end == start => range.end = self.text.len(),
            _ => self.runs.push((start..self.text.len(), part)),
        }
    }

    /// Writes `word`'s runs.
    fn word(&mut self, word: &Word) {
        for (part, s) in word {
            self.put(*part, s);
        }
    }

    /// Ends the line.
    fn end_line(&mut self) {
        self.text.push('\n');
    }

    /// Writes an empty line, which comes before each of a card's parts.
    fn gap(&mut self) {
        self.end_line();
    }

    /// Writes `words` wrapped into lines of at most `width` columns, the
    /// first going on after the `lead` columns already on its line and the
    /// others starting with `rest`. The space between two words takes the
    /// part of the words on both sides of it, where they are the same, so a
    /// heading of several words is one run.
    fn wrap(&mut self, words: &[Word], lead: usize, rest: &str, width: usize) {
        let mut len = lead;
        let mut empty = true;
        let mut last: Option<Part> = None;
        for word in words {
            let wide = word_width(word);
            if !empty && len + 1 + wide > width {
                self.end_line();
                self.put(Part::Text, rest);
                len = rest.chars().count();
                empty = true;
            }
            if !empty {
                let first = word.first().map(|(p, _)| *p);
                let joins = last.filter(|p| first == Some(*p));
                self.put(joins.unwrap_or(Part::Text), " ");
                len += 1;
            }
            self.word(word);
            len += wide;
            empty = false;
            last = word.last().map(|(p, _)| *p);
        }
        self.end_line();
    }

    /// Writes `text` as `part`, wrapped to `width` on lines of its own,
    /// the lines after the first starting with `rest`.
    fn paragraph(&mut self, text: &str, part: Part, rest: &str, width: usize) {
        self.wrap(&words_of(text, part), 0, rest, width);
    }

    /// Writes `heading`, then `text` as `part` after it on the same line,
    /// wrapped to `width`, the later lines starting with `rest`.
    fn headed(&mut self, heading: &str, text: &str, part: Part, rest: &str, width: usize) {
        let mut words = words_of(heading, Part::Heading);
        words.extend(words_of(text, part));
        self.wrap(&words, 0, rest, width);
    }

    /// Writes a heading on a line of its own.
    fn heading(&mut self, heading: &str) {
        self.put(Part::Heading, heading);
        self.end_line();
    }
}

/// Writes the words of a usage line after `lead`, a heading or the spaces
/// under it, breaking the line before a word that would pass `width`; the
/// later lines start under the first word after the node's path, or
/// further left where a word is too wide for that. The path's words are
/// commands, and the rest are classified into options and placeholders.
fn usage_line(
    out: &mut Out,
    lead: (Part, &str),
    words: &[String],
    path_words: usize,
    width: usize,
) {
    out.put(lead.0, lead.1);
    out.put(Part::Text, " ");
    let mut len = lead.1.chars().count() + 1;
    let mut indent = len;
    for (i, word) in words.iter().enumerate() {
        let styled = if i < path_words {
            vec![(Part::Command, word.clone())]
        } else {
            classify(word)
        };
        let wide = word.chars().count();
        if i > path_words && len + 1 + wide > width {
            out.end_line();
            // a word too wide for the indent starts further left
            let spaces = indent.min(width.saturating_sub(wide));
            out.put(Part::Text, &" ".repeat(spaces));
            len = spaces;
        } else if i > 0 {
            let both = if i < path_words {
                Part::Command
            } else {
                Part::Text
            };
            out.put(both, " ");
            len += 1;
        }
        if i == path_words {
            indent = len;
        }
        out.word(&styled);
        len += wide;
    }
    out.end_line();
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

/// How a list's names are styled: as commands' words, or classified into
/// options and placeholders.
#[derive(Clone, Copy)]
enum Names {
    Commands,
    Classified,
}

/// Writes a list of names, each with its text beside it in a column, the
/// text wrapped under itself.
fn list(out: &mut Out, entries: &[(String, &str)], names: Names, width: usize) {
    list_at(out, entries, name_column(entries), names, width);
}

/// Writes a list of names with their text, the names in a column
/// `column` wide.
fn list_at(out: &mut Out, entries: &[(String, &str)], column: usize, names: Names, width: usize) {
    for (name, text) in entries {
        out.put(Part::Text, "  ");
        match names {
            Names::Commands => out.put(Part::Command, name),
            Names::Classified => out.word(&classify(name)),
        }
        if text.is_empty() {
            out.end_line();
            continue;
        }
        let pad = column.saturating_sub(name.chars().count());
        out.put(Part::Text, &" ".repeat(pad));
        let lead = 2 + name.chars().count() + pad;
        out.wrap(
            &words_of(text, Part::Text),
            lead,
            &" ".repeat(column + 2),
            width,
        );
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

/// The card of `node`, wrapped to `width` columns: plain text, the same
/// bytes on a terminal and in a pipe.
pub fn card(node: &CommandNode, width: usize) -> String {
    write_card(node, width).text
}

/// The card of `node`, wrapped to `width` columns and styled as far as a
/// terminal of `support` allows. Its text is the bare card's at every
/// level, and only the escape sequences around the text differ.
pub fn styled(node: &CommandNode, width: usize, support: Support) -> String {
    let width = width.clamp(MIN_WIDTH, MAX_WIDTH);
    render(&write_card(node, width), width, support)
}

/// Writes the card of `node`, wrapped to `width` columns.
fn write_card(node: &CommandNode, width: usize) -> Out {
    let width = width.clamp(MIN_WIDTH, MAX_WIDTH);
    let root = node.parent == "-";
    let mut out = Out::default();
    // 1 and 2: the title and the summary
    out.put(Part::Title, &title(node));
    out.end_line();
    let said = summary(node);
    if !said.is_empty() {
        out.paragraph(&sentence(said), Part::Text, "", width);
    }
    // 3: the usage
    out.gap();
    let path_words = title(node).split(' ').count();
    let under = " ".repeat(words::USAGE.chars().count());
    for (i, line) in usage(node).iter().enumerate() {
        let lead = if i == 0 {
            (Part::Heading, words::USAGE)
        } else {
            (Part::Text, under.as_str())
        };
        usage_line(&mut out, lead, line, path_words, width);
    }
    // 4: the commands
    if root {
        out.gap();
        let groups = groups();
        // one column for every group, as the figure's root card aligns them
        let all: Vec<(String, &str)> = groups
            .iter()
            .flat_map(|(_, nodes)| nodes.iter().map(|c| (c.word.to_owned(), summary(c))))
            .collect();
        let column = name_column(&all);
        for (heading, nodes) in groups {
            out.paragraph(heading, Part::Heading, "", width);
            let entries: Vec<(String, &str)> = nodes
                .iter()
                .map(|c| (c.word.to_owned(), summary(c)))
                .collect();
            list_at(&mut out, &entries, column, Names::Commands, width);
        }
    } else if !node.is_leaf() {
        out.gap();
        out.heading(words::COMMANDS);
        let entries: Vec<(String, &str)> = node
            .children()
            .map(|c| (c.word.to_owned(), summary(c)))
            .collect();
        list(&mut out, &entries, Names::Commands, width);
    }
    // 5: the arguments and options
    if node.is_leaf() && !node.args.is_empty() {
        out.gap();
        out.heading(words::ARGUMENTS);
        let entries: Vec<(String, &str)> =
            node.args.iter().map(|a| (argument(a), a.means)).collect();
        list(&mut out, &entries, Names::Classified, width);
    }
    if node.is_leaf() && !node.options.is_empty() {
        out.gap();
        out.heading(words::OPTIONS);
        let entries: Vec<(String, &str)> =
            node.options.iter().map(|o| (option(o), o.means)).collect();
        list(&mut out, &entries, Names::Classified, width);
    }
    // 6: the detail
    if !node.detail.is_empty() {
        out.gap();
        out.paragraph(node.detail, Part::Text, "", width);
    }
    // 7: the example, one command line that never breaks
    let example = node.example;
    if !example.is_empty() {
        out.gap();
        out.put(Part::Heading, words::EXAMPLE);
        if words::EXAMPLE.chars().count() + 1 + example.chars().count() <= width {
            out.put(Part::Text, " ");
        } else {
            out.end_line();
            out.put(Part::Text, "  ");
        }
        out.put(Part::Example, example);
        out.end_line();
    }
    // 8: the keys that do the same in the TUI
    if let Some(keys) = tui_keys(node) {
        out.gap();
        out.headed(words::IN_THE_TUI, &keys, Part::Text, "  ", width);
    }
    // 9: the related nodes
    if let Some(line) = see_also(node) {
        out.gap();
        out.paragraph(&line, Part::Quiet, "  ", width);
    }
    // 10: how to read the cards of the node's commands
    if !node.is_leaf() {
        out.gap();
        out.paragraph(&words::more_cards(&title(node)), Part::Quiet, "", width);
        if root {
            out.paragraph(words::THE_REST, Part::Quiet, "", width);
        }
    }
    out
}

/// `out` styled for a terminal of `support`, `width` columns wide: each
/// run in its part's SGR, ended by SGR 0. On a vtium console the title is
/// a double-height line, its top half and then its bottom half with the
/// same text, where the title fits in half the width; elsewhere it is one
/// bold row. Bare is the text alone.
///
/// References:
/// - ADR-1407 D7: what each part of a card uses at each level.
fn render(out: &Out, width: usize, support: Support) -> String {
    if support.level == Level::Bare {
        return out.text.clone();
    }
    let native = support.level == Level::Native;
    let mut styled = String::with_capacity(out.text.len() * 2);
    let mut at = 0;
    for (range, part) in &out.runs {
        styled.push_str(out.text.get(at..range.start).unwrap_or_default());
        let run = out.text.get(range.clone()).unwrap_or_default();
        let sgr = sgr(*part, support);
        let sized = |styled: &mut String, size: &str| {
            styled.push_str(size);
            let _ = write!(styled, "\x1b[{sgr}m{run}\x1b[0m");
        };
        if *part == Part::Title && native && run.chars().count() * 2 <= width {
            sized(&mut styled, "\x1b#3");
            styled.push('\n');
            sized(&mut styled, "\x1b#4");
        } else if sgr.is_empty() {
            styled.push_str(run);
        } else {
            sized(&mut styled, "");
        }
        at = range.end;
    }
    styled.push_str(out.text.get(at..).unwrap_or_default());
    styled
}

/// The SGR parameters of `part` on a terminal of `support`, joined by
/// `;`; empty for a part shown as it is. The colors come from the help's
/// roles, so none is blue and the person's palette applies, and without
/// color each role keeps only its attributes.
fn sgr(part: Part, support: Support) -> String {
    let role = |role: Role| role.style(support.color);
    let color = |style: Style| style.fg.map(|c| c.fg().to_string());
    let mut params: Vec<String> = Vec::new();
    match part {
        Part::Text => {}
        Part::Title | Part::Command => params.push("1".into()),
        Part::Heading => {
            let style = role(Role::HelpHeading);
            if style.bold {
                params.push("1".into());
            }
            params.extend(color(style));
        }
        Part::Placeholder => {
            // the placeholder's color is its underline's, never its text's
            let style = Role::HelpPlaceholder.look();
            params.push(if support.curly { "4:3" } else { "4" }.into());
            if support.color && support.underline_color {
                params.extend(style.fg.map(|c| format!("58:5:{}", c.index())));
            }
        }
        Part::Option => params.extend(color(role(Role::HelpOption))),
        Part::Example => {
            params.extend(color(role(Role::HelpExample)));
            if support.level == Level::Native {
                params.push("3".into());
            }
        }
        Part::Quiet => params.push("2".into()),
    }
    params.join(";")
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
        "view:flow" => words::ON_THE_FLOW_TAB,
        "layer:flow-detail" => words::IN_A_PART_S_DETAIL,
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
/// for a node no row names.
pub fn in_the_tui(node: &CommandNode) -> Option<String> {
    tui_keys(node).map(|keys| format!("{} {keys}", words::IN_THE_TUI))
}

/// The keys of `node`'s In the TUI line, after its heading, each as
/// [`tui_key`] names it, joined by `; `. Two rows that read alike are
/// named once.
fn tui_keys(node: &CommandNode) -> Option<String> {
    let mut keys: Vec<String> = Vec::new();
    for key in contract::rows_naming(node.id)
        .into_iter()
        .filter_map(tui_key)
    {
        if !keys.contains(&key) {
            keys.push(key);
        }
    }
    (!keys.is_empty()).then(|| keys.join("; "))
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
/// columns, as plain text. The banner, `about`, is drawn by
/// [`crate::banner`] and has no text here.
pub fn topic(topic: Topic, width: usize) -> Option<String> {
    write_topic(topic, width).map(|out| out.text)
}

/// The text of a topic that is not a command, wrapped to `width` columns
/// and styled as far as a terminal of `support` allows, as [`styled`]
/// styles a card.
pub fn styled_topic(topic: Topic, width: usize, support: Support) -> Option<String> {
    let width = width.clamp(MIN_WIDTH, MAX_WIDTH);
    write_topic(topic, width).map(|out| render(&out, width, support))
}

/// Writes the text of a topic that is not a command, wrapped to `width`
/// columns; none for `about`.
fn write_topic(topic: Topic, width: usize) -> Option<Out> {
    let width = width.clamp(MIN_WIDTH, MAX_WIDTH);
    let mut out = Out::default();
    let (title, said) = match topic {
        Topic::Options => (words::OPTIONS_TITLE, words::OPTIONS_SUMMARY),
        Topic::ExitStatus => (words::EXIT_STATUS_TITLE, words::EXIT_STATUS_SUMMARY),
        Topic::About => return None,
    };
    out.put(Part::Title, title);
    out.end_line();
    out.paragraph(said, Part::Text, "", width);
    out.gap();
    let entries: Vec<(String, &str)> = match topic {
        Topic::Options => {
            out.heading(words::OPTIONS);
            let mut entries: Vec<(String, &str)> = VALUE_OPTIONS
                .iter()
                .map(|o| (format!("{} {}", o.name, o.value), o.does))
                .collect();
            entries.push((super::HELP_OPTIONS.to_owned(), words::HELP_OPTION_DOES));
            entries.push((super::VERSION_OPTION.to_owned(), words::VERSION_DOES));
            entries
        }
        Topic::ExitStatus | Topic::About => EXIT_STATUS
            .iter()
            .map(|(code, means)| (code.to_string(), *means))
            .collect(),
    };
    list(&mut out, &entries, Names::Classified, width);
    Some(out)
}

/// The line that ends a usage error, naming the card of the deepest node
/// the command line's words reached, as `Try vtium-config library take
/// help.`.
pub fn try_line(node: &CommandNode) -> String {
    words::try_card(&title(node))
}

/// What vtium-config says on standard error when `word` names no command
/// of `reached`, the deepest node the words reached, whether the words
/// came after `help` or ran a command: the word, and the commands of
/// `reached` in the order its card lists them, the root's in the root
/// card's groups.
pub fn no_command(reached: &CommandNode, word: &str) -> String {
    let mut commands: Vec<&CommandNode> =
        reached.children().filter(|c| c.group != "steps").collect();
    commands.sort_by_key(|c| GROUPS.iter().position(|&g| g == c.group));
    let names: Vec<&str> = commands.iter().map(|c| c.word).collect();
    let path = title(reached);
    format!(
        "{}\n{}",
        words::not_a_command(word, &path),
        words::commands_of(&path, &names.join(", "))
    )
}
