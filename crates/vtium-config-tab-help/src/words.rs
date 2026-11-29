//! What the Help tab says on screen: the names of its topics, the
//! sentences the Mouse and Commands topics add to the key table's rows,
//! the heading over the keys that work everywhere, the line over a topic's
//! page while the search filters or the page scrolls, and the fact Find
//! shows beside each topic. What each key does comes from ADR-1403's key
//! table, which keeps its text in its rows.
//!
//! References:
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.
//! - ADR-1514 D8, slice 2: the Help tab's words move from its topics.rs to
//!   its words.rs.
//! - crates/AGENTS.md, "Strings on screen", rules 1 to 9.

/// The topic of the Fonts tab, at the left of the Help tab.
pub const TOPIC_FONTS: &str = "Fonts";

/// The topic of the Effects tab.
pub const TOPIC_EFFECTS: &str = "Effects";

/// The topic of the Looks tab.
pub const TOPIC_LOOKS: &str = "Looks";

/// The topic of the Flow tab.
pub const TOPIC_FLOW: &str = "Flow";

/// The topic of the Settings tab.
pub const TOPIC_SETTINGS: &str = "Settings";

/// The topic of the Help tab itself.
pub const TOPIC_HELP: &str = "Help";

/// The topic of the menus and the keys that work everywhere.
pub const TOPIC_MENUS_AND_SAVE: &str = "Menus and Save";

/// The topic of what a click does, and how to select text.
pub const TOPIC_MOUSE: &str = "Mouse";

/// The topic of the command line's commands.
pub const TOPIC_COMMANDS: &str = "Commands";

/// The topic of vtium-config's name, version and logo.
pub const TOPIC_ABOUT: &str = "About";

/// What the Mouse topic says of selecting text, after the clicks. vtium
/// hands a click or a drag with Shift held to its own selection rather
/// than to a program that reads the mouse, as xterm does, unless the
/// program asks for Shift with XTSHIFTESCAPE, which vtium-config never
/// sends.
pub const SELECT_WITH_SHIFT: &str =
    "To select text to copy while vtium-config has the mouse, hold [Shift] and drag.";

/// What the Commands topic says first, over the commands.
pub const COMMANDS_FROM_A_SHELL: &str =
    "Each command works from a shell, in a terminal of any size, as vtium-config COMMAND.";

/// What the Commands topic says last, under the commands.
pub const HELP_ON_ONE_COMMAND: &str = "Help on one command: vtium-config --help COMMAND.";

/// The heading over the grid of the keys that work on every tab, near the
/// end of each tab's topic.
pub const EVERYWHERE: &str = "Everywhere";

/// The line over the page while the search matches no topic.
pub const NO_TOPIC_MATCHES: &str = "No topic matches";

/// How many of a topic's lines the search matches, after the topic's name
/// over its page.
pub fn lines_matching(n: usize) -> String {
    match n {
        1 => "1 line matches".to_owned(),
        n => format!("{n} lines match"),
    }
}

/// Which of a topic's lines show, after the topic's name over its page,
/// while the page is longer than the pane.
pub fn lines_shown(first: usize, last: usize, len: usize) -> String {
    format!("lines {first} to {last} of {len}")
}

/// The fact Find shows beside a tab's topic or Menus and Save: how many
/// keys it gives.
pub fn key_count(n: usize) -> String {
    match n {
        1 => "1 key".to_owned(),
        n => format!("{n} keys"),
    }
}

/// The fact Find shows beside the Mouse topic: how many clicks it gives.
pub fn click_count(n: usize) -> String {
    match n {
        1 => "1 click".to_owned(),
        n => format!("{n} clicks"),
    }
}

/// The fact Find shows beside the Commands topic: how many commands it
/// gives.
pub fn command_count(n: usize) -> String {
    match n {
        1 => "1 command".to_owned(),
        n => format!("{n} commands"),
    }
}

/// The fact Find shows beside the About topic.
pub const THE_VERSION: &str = "the version";
