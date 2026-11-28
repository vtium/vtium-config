# vtium-config-widgets fuzz target

A cargo-fuzz target in its own workspace, so the main workspace and CI never build it or pull `libfuzzer-sys`. The terminal's bytes are untrusted, and the rebuilt TUI's key decoder reads every one of them, so the decoder runs under fuzzing (ADR-1206 D2). The target depends on this crate. Run it on nightly from this directory: `cargo +nightly fuzz run keys corpus/keys seeds/keys`. Your own corpus directory comes first and the seeds after it.

From the repository's root, `make fuzz FUZZ_TARGETS=vtium-config-widgets:keys` runs the target from a fresh corpus outside the repository, with the seeds copied in. It appends a row to `runs.tsv`, which records how long each run lasted, against which commit, and what it found.

| Path | What it is |
|---|---|
| `fuzz_targets/keys.rs` | Any bytes as what the terminal sends, read by `keys::Decoder` in reads that the input's first byte cuts, with a reply awaited or not after each read. The target checks that nothing panics and that every key writes its action bar form. For bytes with no ESC, one read gives the same events as one read per byte. It reaches the plain keys, UTF-8, the C0 controls, Alt and a key, CSI and SS3 keys with their modifiers, mouse reports, and the replies with their strings. |
| `seeds/keys/` | A letter, arrows with Ctrl, Alt and a letter with F10 and a click, two replies, and UTF-8 with Ctrl+S and Ctrl+C. |
| `runs.tsv` | One row for each run of `make fuzz`. |
| `Cargo.toml`, `Cargo.lock` | The fuzz crate and its pinned dependencies. |
| `.gitignore` | Leaves out `target`, `corpus`, `artifacts` and `coverage`. |
