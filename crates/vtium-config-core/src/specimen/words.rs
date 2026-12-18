//! Text on the Fonts tab's sample characters card.

/// The prompt and its output in a wide pane or a narrow one.
pub(super) const SHELL: [(&str, &str); 2] = [
    (
        "dev@host:~/src$ grep -n 'main' src/*.rs",
        "src/main.rs:12:fn main() -> Result<(), Error>",
    ),
    ("$ grep -n 'main' src/*.rs", "src/main.rs:12:fn main()"),
];

/// Similar shapes and a line of mixed case on the sample card.
pub(super) const COMPARE: &str = "0OQ 1Il| 2Z 5S 8B rn m 0123456789";

/// A sentence that uses every English letter on the sample card.
pub(super) const SENTENCE: &str = "The quick brown fox jumps over the lazy dog.";

/// Box drawing, common operators, and punctuation on the sample card.
pub(super) const SYMBOLS: &str = r"┌─┬─┐ ├─┼─┤ ░▒▓█ ←↑→↓ != [] ()";

/// The two cases side by side where the sample card is wide enough.
pub(super) const ALPHABET: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ abcdefghijklmnopqrstuvwxyz";
