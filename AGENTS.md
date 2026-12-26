# AGENTS.md

How to work on vtium-config. [vtium's AGENTS.md](https://github.com/vtium/vtium/blob/main/AGENTS.md) sets how changes are written, reviewed, signed and merged, and [its Writing rules](https://github.com/vtium/vtium/blob/main/docs/AGENTS.md#writing) hold here too. This file covers only what is different in this repository.

## Checks

[The guides for contributors](docs/contributing/index.md) show how to build, run and check a change, step by step.

`make check` runs every check a pull request needs, and `make help` lists the others. While you work, run the tests of the crates you touch, as in `cargo nextest run -p vtium-config-tab-looks`.

- Some tests run vtium's console and font helper. `make programs` builds both from the pinned vtium, and `make test` runs that first. Name others by their absolute paths in `VTIUM_TEST_CONSOLE` and `VTIUM_TEST_FONT_HELPER`.
- `make deny` fails on a crate whose license or source `deny.toml` does not allow. Read a new license before you add it there.
- A full test build fills about 45 GB. `CARGO_PROFILE_DEV_DEBUG=0` leaves out the debugging information, as the check on GitHub does.

## vtium's crates

- Every crate of vtium is named once, in the root `Cargo.toml`, and all at one commit. A crate's own manifest says `vtium-term.workspace = true`. Two commits of vtium would give Rust two unrelated copies of each type, and `crates/vtium-config-core/tests/one_revision.rs` fails when that happens.
- `make pin REVISION=<commit>` moves the commit. Commit `Cargo.toml` and `Cargo.lock` together.
- The workflow `nightly.yml` runs the checks against vtium's newest commit once a day, and commits no pin. Its header says which branch of vtium it takes and how to read a failed night.
- A test that needs a file of vtium takes it from `vtium_settings::tree` or `vtium_settings::EXAMPLE`, which hold the files of the pinned commit. Never copy one here, and never name one by a path outside this repository. When vtium offers no name for the file, add the name in vtium first.
- A change that needs both repositories lands in vtium first. The pull request here then moves the pin.

## Tables, screens and words

- The TUI's keys and commands come from the tables under `docs/architecture`. vtium's records ADR-1201, ADR-1403 and ADR-1407 explain them, and the tables are kept here. After you edit one, run `VTIUM_CONFIG_BLESS=1 cargo test -p vtium-config-widgets`, which writes `contract/text.rs` and `docs/reference/vtium-config-keys.md` again.
- Only the maintainer approves a screen baseline. Each folder of baselines has an `unapproved.tsv`. Never take a row off it, and never accept a baseline that moved without a change that explains it.
- `make bless STORES='tab-looks screens'` writes the baselines of those folders again and lists each one that moved as unapproved. `make picture-sheet BASE=<commit>` makes the page on which the maintainer approves them, from what is committed, and `make picture-sheet APPLY=<file>` takes the rows they approved off the lists. Both run vtium's own programs on this tree, and `crates/vtium-config/baseline-stores.conf` names the folders.
- `make strings-check` runs vtium's words check on the crates that `tools/strings` lists. The dictionary stays in vtium.
- `make claims` runs vtium's check of the claim files, such as `docs/releasing.claims.tsv`, which list the code that a page rests on. When it fails, correct the page and the row together.

## Decisions

Decision records of this repository are numbered 2200 to 2399. A number from 1000 to 1599 names a record of vtium.
