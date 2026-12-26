# Find a string and edit it

Every string of more than one word that vtium-config shows lives in a file named `words.rs`, beside the code that shows it. Each string there is a named item: a constant for a fixed text, or a small function for a text that takes values. vtium's page [Edit the words vtium shows](https://github.com/vtium/vtium/blob/main/docs/contributing/strings.md#what-a-wordsrs-holds) describes the file and [how the words read](https://github.com/vtium/vtium/blob/main/docs/contributing/strings.md#how-the-words-read), and its rules hold here.

## Search for its words

Pick a few words that sit on one line of the screen, and search the words.rs files for them. The Flow tab says "These input devices go to the active terminal." beside its roaming inputs:

```sh
rg -F -n 'These input devices go' -g words.rs crates
```

```text
crates/vtium-config-tab-flow/src/words.rs:100:pub const ROAMING_ABOUT: &str = "These input devices go to the active terminal.";
```

`-F` reads the text as it is, so a bracket or a dot matches itself. Search for a short run of words, because the screen wraps a long text over several lines, and the search cannot match across a line break.

The path names the crate, and the crate names the screen: `vtium-config-tab-flow` is the Flow tab. A module folder with screens of its own has its own words.rs, such as `crates/vtium-config-tab-flow/src/edit/words.rs` for the Flow tab's editor. The doc comment above the item says where the text shows.

## When the text holds a number or a name

A text that takes values comes from a function, and the words.rs writes each value as a named placeholder in braces. The Fonts tab counts the files of a group, as in `5 files · 1 active`, and this function writes the count:

```rust
pub fn count(shown: usize, active: usize) -> String {
    let shown = files(shown);
    format!("{shown} · {active} active")
}
```

So search for the words that stay the same, and let a pattern stand for each value:

```sh
rg -n '\{\w+\} active' -g words.rs crates
```

`\{\w+\}` matches any placeholder, such as `{active}`. A name, a path or a key's name reaches a text the same way, as a value.

## When the search finds nothing

- **A key's label or meaning** is a row of the key table, `docs/architecture/platform/ADR-1403-keys.tsv`.
- **A command's or an option's help** is a row of `ADR-1407-commands.tsv` or `ADR-1407-options.tsv`, in the same folder.
- **A one-word label,** such as a menu's title or a tab's name, may stay in the code that draws it. Search all of `crates/` for it with its quotes, as `rg -F '"File"' crates`, which finds the File menu's title in `crates/vtium-config-widgets/src/frame/top.rs`.
- **A setting's description** and the messages about a `vtium.conf` come from vtium's crate vtium-settings. Change them [in vtium](https://github.com/vtium/vtium/blob/main/docs/contributing/find-a-string.md), and then move the pin here with `make pin`.

## Find it from a snapshot

Tests keep a text snapshot of each screen. When you know the screen but not its exact words, search the snapshots for any words you remember:

```sh
rg -l -F 'These input devices go' crates/*/tests
```

Each file's name says the screen and the terminal's size, such as `crates/vtium-config-tab-flow/tests/snapshots/example-paths-roaming-100x30.txt`. Open the file and read the text at the place you saw it. Then search the words.rs files for a few of its words, as above.

## Find where the code uses it

Code names each item as `words::NAME`, so a search for that path finds each place that shows it:

```sh
rg -n 'words::ROAMING_ABOUT' crates
```

```text
crates/vtium-config-tab-flow/src/page/layout.rs:750:    for (i, line) in wrap(words::ROAMING_ABOUT, room, 3).into_iter().enumerate() {
```

Here the layout wraps the text onto at most three lines, so a longer text is cut short on screen.

## Edit it

1. Change only the text between the quotes, and keep each `{name}` as it is. In a table, change only the text of the row's column.
2. After an edit of a table, run `VTIUM_CONFIG_BLESS=1 cargo test -p vtium-config-widgets`, which writes the tables into the code again.
3. Run `make strings-check`. It names the file, the line and the rule of each text that breaks one, and vtium's page lists [what the check fails on](https://github.com/vtium/vtium/blob/main/docs/contributing/strings.md#what-the-check-fails-on). The dictionary of terms is in vtium, so a new term starts with a change there.
4. Look at the screen, as [Build and run vtium-config](build-and-run.md#look-at-the-screens-with-sample-data) describes.

Next: [Check a change before it lands](check-a-change.md).
