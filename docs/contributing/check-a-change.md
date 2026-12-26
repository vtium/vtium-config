# Check a change before it lands

Run the checks that your change reaches while you work, write again on purpose the files that pin what you changed, and then open a pull request.

## While you work

Run the formatter, clippy and the tests of each crate you changed. For a change to the Flow tab's words:

```sh
make fmt clippy strings-check
make programs
cargo nextest run -p vtium-config-tab-flow
```

`make programs` builds the console and the font helper that some tests run. `cargo test` works in place of `cargo nextest run`, and runs one test program after another.

A change to one crate can also move the tests of the crates that use it, such as the screens that vtium-config draws from every tab. This command lists the crate and every crate that depends on it, ready for `cargo nextest run`:

```sh
cargo tree -q -i vtium-config-tab-flow -e normal,dev --prefix none | sed 's/ .*//' | sort -u | sed 's/^/-p /'
```

For the Flow tab, it prints `-p vtium-config`, `-p vtium-config-tab-flow` and `-p vtium-tui-review`. Run those crates' tests with `--no-fail-fast`, so that one run shows every test the change moved:

```sh
cargo nextest run --no-fail-fast -p vtium-config -p vtium-config-tab-flow -p vtium-tui-review
```

A page under `docs/` that rests on the code can have a claim file beside it, such as `check-a-change.claims.tsv` for this page. Each row names a claim, a file and a symbol in that file. `make claims` fails when the file is gone or no longer defines the symbol. Correct the page and the row together. The help of [vtium's script](https://github.com/vtium/vtium/blob/main/docs/scripts/claims) says what a symbol can be.

## Write the pinned screens again, on purpose

Tests compare each screen with a baseline, a committed text file that shows the screen as a person sees it. After a change that moves screens, write the baselines again:

```sh
make bless
```

`make bless` writes the moved baselines of every folder that `crates/vtium-config/baseline-stores.conf` names, and lists each one as unapproved. `make bless STORES='tab-flow screens'` writes only the folders you name. Then read every changed file with `git diff`. The diff should show your change and nothing else, so find out why before you go on when it shows more.

The maintainer approves the baselines, and a folder's `unapproved.tsv` lists those that wait. An unapproved baseline that moves fails no test. An approved one does, and `make bless` does not write an approved baseline of `crates/vtium-config/tests/screens/` until you list it yourself. Add a row with the baseline's name, a tab and the reason to the `unapproved.tsv` there, and run `make bless` again.

Some files hold screens or words outside those folders:

| What you changed | What writes the files again |
|---|---|
| The key table, `ADR-1403-keys.tsv`, or the tables of commands and options | `VTIUM_CONFIG_BLESS=1 cargo test -p vtium-config-widgets` writes the compiled tables and [the page of keys](../reference/vtium-config-keys.md). Run it before the others. |
| A command's help | `VTIUM_CONFIG_BLESS=1 cargo test -p vtium-config-core` writes the help cards, and `make man` writes the man page. |
| A completion script, `crates/vtium-config-core/src/complete/script.*` | `VTIUM_CONFIG_BLESS=1 cargo test -p vtium-config --test completion` writes the copy that is installed. |
| A screen that the design notes show | `VTIUM_CONFIG_BLESS=1 cargo test -p vtium-tui-review --test book -- --nocapture` writes the screen into its chapter, and names each place it wrote. Check the *Marks* line under each one by hand. |

vtium's site holds [the guides for people who use vtium-config](https://github.com/vtium/vtium/blob/main/docs/configure.md), and they can quote a screen's words too. Search `docs/` in a checkout of vtium for the old words, and correct the pages there in a pull request of their own.

## Commit the change

Make two commits on a branch of your own. The first holds the change. The second holds the files that the commands above wrote, so its diff shows each screen that moved:

```sh
git switch -c words/flow-roaming main
git add crates/vtium-config-tab-flow/src/words.rs
git commit -m "fix(tab-flow): the roaming inputs say where they type"
git add crates docs
git commit -m "test: the baselines show the roaming inputs' new words"
```

Every commit is signed with an SSH key, as in vtium. The section [Licence](https://github.com/vtium/vtium/blob/main/CONTRIBUTING.md#licence) of vtium's CONTRIBUTING.md says how to set signing up.

## Open the pull request

`make check` runs every check a pull request needs. Run it once at the end, because a full test build takes a long time and about 45 GB. `CARGO_PROFILE_DEV_DEBUG=0 make check` leaves out the debugging information and needs less.

Push the branch and open a pull request against `main`. GitHub runs `make check`, `make test-default` and `make test-build-settings` on it. When baselines moved, the maintainer approves them on the page that `make picture-sheet BASE=<commit>` writes, where `<commit>` is where your branch starts.

Back to [the guides for contributors](index.md).
