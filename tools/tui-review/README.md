# tui-review: looking at vtium-config's TUI

The tools here show vtium-config's TUI to the people who review it. They draw its screen baselines as pictures, open the TUI on a fixture's machine in your own terminal, and play a macro with no terminal, writing each screenshot as text. None of them is a gate. The design notes book on vtium-config, under `docs/design-notes/vtium-config/`, was drawn with `tui-macro`, and a test checks that the chapters a macro draws still match the TUI.

| Command | What it does |
|---|---|
| `make tui-shots` | Draws every screen baseline as a PNG through vtium's renderer in unifont, into `target/tui-shots/` or `OUT=DIR`. |
| `make tui-demo FIXTURE=draft` | Opens the TUI in this terminal on the screen map's machine, with the configuration workstation open as a draft. `FIXTURE=large` opens the large machine, and `FIXTURE=book` opens the book's laptop as chapter 1 starts. |
| `make tui-macro MACRO=FILE` | Plays the macro on the book's laptop with no terminal, at 100×30, and writes each screenshot into `target/tui-macro/NAME/`. |

## The demo

`tui-demo` runs the TUI in its own process, with the six tabs the binary builds, in your terminal. `tools/tui-review/demo` makes a throwaway directory and points `HOME` and every XDG directory into it, and removes the directory when the TUI leaves. `tui-demo` refuses to start unless that directory is fresh, empty and named by its real path. It refuses to run as root too, so nothing the TUI writes reaches your own files. Changes, new configurations and renames last until the TUI leaves. The demo has no font helper, so the previews show their written form.

On the baselines' two machines, Save and the check say that the demo cannot run them. On the book's laptop, Save installs the configuration in memory, puts the version it replaces at the top of History, and checks the fonts again. The laptop runs a vtium on VT 1 that reloads, so each Save reloads it there, and Save asks whether to restart vtium only where a changed key waits for a restart.

## The book's laptop

The book's story runs on padnoir, a laptop with one built-in display, eDP-1, an HDMI port with nothing connected, its keyboard, its touchpad, the ThinkPad buttons and a power button. The screen baselines' machine opens another configuration on other displays, so `src/book.rs` builds padnoir from vtium-config-core's fixtures. Its fonts, effects, color schemes and pointers are the ones the screen map's machine finds. The configuration padnoir holds chapter 1's `/etc/vtium/vtium.conf`, `book/padnoir.conf`, with the font set cullet-mono, `book/cullet-mono.vtfrit`. The check finds what `vtium check-config` finds in the fonts on this machine, in the console's own sentences, so chapter 1 counts 4 problems.

## Playing a macro

`tui-macro` plays a macro through vtium-config's own loop, drawn without color, as `vtium config tui --macro` plays it. A macro with `Set Live` plays live on the machine in memory, so its Save installs there. A live run leaves out the step that marks the top row LIVE, so each screen is the one a person sees. A chapter can start from the state the chapter before it left, changes not saved included, because vtium-config opens a draft with the changes it holds. Any other macro rehearses on a scratch copy.

`CONSOLE=vtium` plays in a terminal that answers as a vtium console, so the Looks tab's Use applies a look to it. By default the macro plays in another terminal, where Use says that this terminal is not a vtium console. `MACHINE=screenmap`, `large` or `fresh` plays on a screen baselines' fixture instead of the laptop. `SIZE=80x25` plays at the minimum size. These options of `tui-macro` set up the book's later chapters, and `ARGS='...'` passes them:

| Option | What it sets |
|---|---|
| `--chapter N` | The laptop as chapter N starts, for each chapter a macro under `book/` draws; the options below change that start |
| `--conf FILE` | The open configuration's text, and the installed text it was made from |
| `--installed FILE` | The installed text alone, so the configuration holds changes not saved |
| `--name NAME` | The open configuration's name, padnoir by default |
| `--frit NAME=FILE` | Another installed font set |
| `--draft NAME=FILE` | Another configuration of the person's |
| `--version NAME:NUMBER:WHEN:FILE` | A version in History, WHEN in seconds since 1970, newest first |
| `--problems FILE` | Lines the check reports beside what it finds in the fonts |
| `--on-disk FILE` | The installed text Save's read finds instead, as when root edited the file by hand |
| `--devices screenmap` | The screen map's devices in place of the laptop's |
| `--save-at SECONDS` | When the first Save happens; each later Save is ten minutes on |

Each chapter's screens play in a vtium console at 100×30, from the laptop as the chapter starts. The macros under `book/` draw the chapters' screens, including the examples at 80×25 in chapters 1 and 2.

```sh
make tui-macro MACRO=tools/tui-review/book/01-first-run.vtmacro CONSOLE=vtium
make tui-macro MACRO=tools/tui-review/book/02-fonts.vtmacro CONSOLE=vtium ARGS='--chapter 2'
make tui-macro MACRO=tools/tui-review/book/02-font-and-size.vtmacro CONSOLE=vtium ARGS='--chapter 2'
make tui-macro MACRO=tools/tui-review/book/02-small.vtmacro CONSOLE=vtium SIZE=80x25 ARGS='--chapter 2'
make tui-macro MACRO=tools/tui-review/book/03-saving.vtmacro CONSOLE=vtium ARGS='--chapter 3'
make tui-macro MACRO=tools/tui-review/book/04-changed-on-disk.vtmacro CONSOLE=vtium ARGS='--chapter 4'
make tui-macro MACRO=tools/tui-review/book/05-schemes.vtmacro CONSOLE=vtium ARGS='--chapter 5'
make tui-macro MACRO=tools/tui-review/book/05-effects.vtmacro CONSOLE=vtium ARGS='--chapter 5'
make tui-macro MACRO=tools/tui-review/book/06-flow.vtmacro CONSOLE=vtium ARGS='--chapter 6'
make tui-macro MACRO=tools/tui-review/book/07-settings.vtmacro CONSOLE=vtium ARGS='--chapter 7'
make tui-macro MACRO=tools/tui-review/book/08-search.vtmacro CONSOLE=vtium ARGS='--chapter 8'
make tui-macro MACRO=tools/tui-review/book/09-history.vtmacro CONSOLE=vtium ARGS='--chapter 9'
make tui-macro MACRO=tools/tui-review/book/10-locate.vtmacro CONSOLE=vtium ARGS='--chapter 10'
make tui-macro MACRO=tools/tui-review/book/10-problems-and-fonts.vtmacro CONSOLE=vtium ARGS='--chapter 10'
make tui-macro MACRO=tools/tui-review/book/11-live.vtmacro CONSOLE=vtium ARGS='--chapter 11'
```

The configurations those chapters start from are files under `book/`: `03-saving.conf` holds chapter 2's change of size, `04-on-disk.conf` the installed file as root edits it in chapter 4, `05-looks.conf` starts chapter 5, `06-flow.conf` adds Evening and `07-work.conf` adds the work group for chapters 7 through 9. Chapter 10's screens start from chapter 5's file, and chapter 11's live run too.

Each screenshot lands as `NAME.txt`, beside every step's screen as `step-NNNN.txt`. The book prints each screen's rows with the spaces at their ends removed.

## The book's test

`cargo test -p vtium-tui-review --test book`, which `make test-tools` runs, plays each macro above on the laptop as its chapter starts, in a vtium console. It checks that the chapter prints every screenshot the macro takes, row for row, each in a block of its own. A macro takes its screenshots in the order its chapter prints them, so a screenshot that draws another one's screen fails. It also checks that the Actions menu offers the same items in either terminal, with no Try live, and that the laptop's Save reloads vtium and asks about a restart only for a key that waits for one. When a change to the TUI moves one of those screens, the test names the chapter and the screen and shows how the TUI draws it now.

To draw the book again, run the test with `VTIUM_CONFIG_BLESS=1`:

```sh
VTIUM_CONFIG_BLESS=1 cargo test -p vtium-tui-review --test book -- --nocapture
```

The test then writes each moved screen into its chapter, in place, and passes. It prints the chapter and line of each block it rewrote. A moved screen's block lies between the blocks of the screenshots before and after it, and no other screenshot takes it. The block also has as many rows as the screen, and at least half of those rows are the same. The test rewrites only that block's rows, so the prose, the other blocks and the line endings stay as they were. Where no block fits a moved screen, the test names the screen, leaves its chapter as it was, and fails. Replace that block by hand.

The *Marks* line under a block says which letters are bold and which row is highlighted, which a text screenshot does not show. The test keeps that line as written, so check it against each screen the test rewrote.
