//! The help cards styled for the terminal they print on: the same text at
//! every level, with only the escape sequences around it differing. Every
//! card and topic is rendered at each level, with and without color, and
//! with its escape sequences and the second row of a double-height title
//! removed it reads exactly as the bare card. Under `NO_COLOR` a card
//! keeps its bold, its underlines and its double-size title and sends no
//! color. The card of D3's leaf is kept as a snapshot at partial and at
//! native, its escape sequences written as `\e`, so a change to the
//! styling shows row by row.
//!
//! `VTIUM_CONFIG_BLESS=1` writes a snapshot that differs; a person reads
//! the change row by row before it is committed.
//!
//! References:
//! - ADR-1407 D7: the same text at every level, the test that removes the
//!   escape sequences and the second row of a double-height title, and
//!   what each part of a card uses at each level.
//! - ADR-1407 D4: the levels, and color as a switch of its own.

use std::path::PathBuf;

use vtium_config_core::help::card::{self, Topic};
use vtium_config_terminal::probe::{Level, Support};
use vtium_config_widgets::contract;

/// Every kind of terminal a card can print on: bare; partial without
/// color, with color, and with the curly underline and its color; and
/// native with color and under `NO_COLOR`.
const SUPPORTS: [Support; 6] = [
    Support::BARE,
    Support {
        level: Level::Partial,
        color: false,
        curly: false,
        underline_color: false,
    },
    Support {
        level: Level::Partial,
        color: true,
        curly: false,
        underline_color: false,
    },
    Support {
        level: Level::Partial,
        color: true,
        curly: true,
        underline_color: true,
    },
    NATIVE,
    NATIVE_NO_COLOR,
];

/// A vtium console.
const NATIVE: Support = Support {
    level: Level::Native,
    color: true,
    curly: true,
    underline_color: true,
};

/// A vtium console under `NO_COLOR`, as the probe gives it.
const NATIVE_NO_COLOR: Support = Support {
    level: Level::Native,
    color: false,
    curly: true,
    underline_color: false,
};

/// `styled` with its escape sequences removed, and the row after each
/// row that starts a double-height line's top half, which repeats it.
/// Panics on an escape sequence a card never sends: only SGR and the line
/// sizes of ESC # 3 to 6.
fn plain(styled: &str) -> String {
    let mut text = String::new();
    let mut chars = styled.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\x1b' {
            text.push(c);
            continue;
        }
        match chars.next() {
            Some('[') => {
                let mut params = String::new();
                let end = loop {
                    match chars.next() {
                        Some(p) if ('\x30'..='\x3f').contains(&p) => params.push(p),
                        other => break other,
                    }
                };
                assert_eq!(end, Some('m'), "a CSI that is not SGR: {params:?}");
            }
            Some('#') => {
                let size = chars.next();
                assert!(
                    matches!(size, Some('3'..='6')),
                    "ESC # {size:?} is no line size"
                );
            }
            other => panic!("an escape sequence a card never sends: ESC {other:?}"),
        }
    }
    let mut lines = Vec::new();
    let mut skip = false;
    for (line, raw) in text.split('\n').zip(styled.split('\n')) {
        if skip {
            skip = false;
            assert!(
                raw.starts_with("\x1b#4"),
                "a double-height top half without its bottom half"
            );
            continue;
        }
        skip = raw.starts_with("\x1b#3");
        lines.push(line);
    }
    lines.join("\n")
}

/// Every card and topic of the help, by a name for messages, as `render`
/// gives it at `width` on a terminal of `support`.
fn every_text(width: usize, support: Support) -> Vec<(String, String)> {
    let mut all: Vec<(String, String)> = contract::commands()
        .iter()
        .map(|n| (n.id.to_owned(), card::styled(n, width, support)))
        .collect();
    for topic in [Topic::Options, Topic::ExitStatus] {
        let text = card::styled_topic(topic, width, support).unwrap_or_default();
        all.push((topic.word().to_owned(), text));
    }
    all
}

/// Every card and topic at every level, with its escape sequences and the
/// second row of a double-height title removed, reads exactly as the bare
/// card. A bare card holds no escape byte, and every other level styles
/// every card, so the comparison is never between two plain texts.
#[test]
fn every_card_at_every_level_reads_as_the_bare_card() {
    for width in [card::MAX_WIDTH, card::PIPE_WIDTH, 50, 20] {
        let bare = every_text(width, Support::BARE);
        for (name, text) in &bare {
            assert!(!text.contains('\x1b'), "{name} at {width}: bare holds ESC");
            assert!(!text.is_empty(), "{name}");
        }
        for (i, support) in SUPPORTS.into_iter().enumerate().skip(1) {
            for ((name, styled), (_, want)) in every_text(width, support).iter().zip(&bare) {
                assert!(
                    styled.contains('\x1b'),
                    "{name} at {width}, level {i}: nothing styled"
                );
                assert_eq!(
                    &plain(styled),
                    want,
                    "{name} at {width}, level {i}: the text differs from the bare card"
                );
            }
        }
    }
    // the bare card is the card that `card` gives a pipe
    let root = contract::command_root().expect("the root");
    assert_eq!(
        card::styled(root, card::PIPE_WIDTH, Support::BARE),
        card::card(root, card::PIPE_WIDTH)
    );
}

/// The parameters of every SGR in `text`, each split at its `;`.
fn sgr_params(text: &str) -> Vec<String> {
    text.split("\x1b[")
        .skip(1)
        .filter_map(|s| s.split_once('m'))
        .flat_map(|(p, _)| p.split(';').map(str::to_owned).collect::<Vec<_>>())
        .collect()
}

/// Whether an SGR parameter sets a color: a text color, the default text
/// color, or the underline's color.
fn is_color(param: &str) -> bool {
    let head = param.split(':').next().unwrap_or_default();
    matches!(
        head.parse::<u16>(),
        Ok(30..=39 | 40..=49 | 58 | 59 | 90..=97 | 100..=107)
    )
}

/// On a vtium console under `NO_COLOR`, every card keeps its bold, its
/// curly underlines, its italic example and its double-size title, and
/// sends no color.
#[test]
fn no_color_keeps_the_attributes_and_sends_no_color() {
    for (name, text) in every_text(card::MAX_WIDTH, NATIVE_NO_COLOR) {
        let params = sgr_params(&text);
        assert!(
            !params.iter().any(|p| is_color(p)),
            "{name}: a color under NO_COLOR: {params:?}"
        );
        assert!(params.iter().any(|p| p == "1"), "{name}: no bold");
    }
    let card = card::styled(leaf(), card::MAX_WIDTH, NATIVE_NO_COLOR);
    assert!(card.starts_with("\x1b#3\x1b[1mvtium-config library take look\x1b[0m\n\x1b#4"));
    let params = sgr_params(&card);
    for kept in ["1", "4:3", "3", "2"] {
        assert!(params.iter().any(|p| p == kept), "SGR {kept} is gone");
    }
    // with color, the same card colors its parts
    let colored = sgr_params(&card::styled(leaf(), card::MAX_WIDTH, NATIVE));
    assert!(colored.iter().any(|p| is_color(p)));
}

/// The native title is a double-height line where it fits in half the
/// columns, and one bold row where it does not.
#[test]
fn the_native_title_is_double_height_where_it_fits() {
    let title = "vtium-config library take look";
    let wide = card::styled(leaf(), card::MAX_WIDTH, NATIVE);
    assert!(wide.starts_with(&format!(
        "\x1b#3\x1b[1m{title}\x1b[0m\n\x1b#4\x1b[1m{title}\x1b[0m\n"
    )));
    let narrow = card::styled(leaf(), 50, NATIVE);
    assert!(narrow.starts_with(&format!("\x1b[1m{title}\x1b[0m\n")));
    assert!(!narrow.contains("\x1b#"));
    // partial never sizes a line
    let partial = card::styled(leaf(), card::MAX_WIDTH, SUPPORTS[2]);
    assert!(!partial.contains("\x1b#"));
}

/// The leaf of D3's figures, `library take look`.
fn leaf() -> &'static contract::CommandNode {
    contract::command("library.take.look").expect("the leaf")
}

/// Compares `text`, its ESC bytes written as `\e`, with the snapshot
/// `name` in `tests/cards/`, or writes it under `VTIUM_CONFIG_BLESS`.
fn check(name: &str, text: &str) {
    let text = text.replace('\x1b', "\\e");
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/cards")
        .join(name);
    if std::env::var_os("VTIUM_CONFIG_BLESS").is_some() {
        std::fs::write(&path, &text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        return;
    }
    let want = std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "{}: {e}; rerun with VTIUM_CONFIG_BLESS=1 to write it",
            path.display()
        )
    });
    assert_eq!(
        text,
        want,
        "{} differs; rerun with VTIUM_CONFIG_BLESS=1 to write it",
        path.display()
    );
}

/// The leaf's card at partial with color and at native, as snapshots: each
/// part in its role's style.
#[test]
fn the_leaf_s_styled_cards_match_their_snapshots() {
    check(
        "library-take-look-partial-80.txt",
        &card::styled(leaf(), card::MAX_WIDTH, SUPPORTS[2]),
    );
    check(
        "library-take-look-native-80.txt",
        &card::styled(leaf(), card::MAX_WIDTH, NATIVE),
    );
}
