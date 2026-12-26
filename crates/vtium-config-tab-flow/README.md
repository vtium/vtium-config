# vtium-config-tab-flow

This crate holds vtium-config's Flow tab. The tab draws the open configuration as one page of paths, each joining displays and inputs to a terminal, the way vtium joins them when it runs. The page has three sections. CONFIGURATION shows the paths vtium.conf holds, with the inputs that roam and the path to Nowhere. NEW PATH holds the path the person builds, and PARTS lists the displays, terminals, inputs and looks to build it from. The page scrolls as a whole, and the arrow keys move the highlight from box to box.

The tab implements the `Tab` trait of vtium-config-widgets over the shared state, the action and the commands of vtium-config-core, and the shell holds it as a trait object. It draws only into the area of the screen the frame gives it, and it reads the shared state without changing it. Every change it asks for is a command that the shell applies. The tab depends on no other tab's crate and not on the shell's.

Besides the page, the tab opens three screens over it. The first is a part's detail, with its label and the choices that narrow what it matches. The second shows a display or an input of a path, read-only. The third lists the inputs that are neither keyboards nor pointers. The editing lives in `src/edit/`. Enter on a path's terminal opens the terminal's card, whose lines with choices open the list box under the line. NEW PATH adds a path with `a`, and `e` takes a path back into NEW PATH to revise it. Enter on a template opens its stage's part maker, and a maker's choice by one match key opens its picker. A part's detail sets its label. Each change to the configuration is one command.

The page draws in the console's sixteen colors through the color roles. Under `NO_COLOR` or on a monochrome console, each state of a box keeps its words or its glyph. These are `in no path`, `not connected`, `✓` for a picked part, a double border for a template, a dashed border in NEW PATH, and a heavy border for the highlighted box.

The crate forbids unsafe code and denies the lints that find a panic: unchecked indexing, and `unwrap`, `expect`, `panic!`, `unreachable!` and `todo!`. A vtium.conf and the devices present are untrusted input.

| Path | What it is |
|---|---|
| `src/lib.rs` | The tab: its state, the level open over the page, and its `Tab` methods, which turn each action into the commands it returns. The model of the open document is kept until the document or the devices change. |
| `src/paths.rs` | The configuration read as paths, with the roaming inputs and the path to Nowhere; NEW PATH's path, which Space fills; and each part's title in a reader's words. |
| `src/parts.rs` | The parts PARTS offers, made from the devices present, the draft's rules and labels and the special parts, and merged again when the devices change; and a part's detail. |
| `src/inputs.rs` | The inputs sorted into keyboards, pointers and the other inputs; which terminals hold a device; and the list of the other inputs. |
| `src/info.rs` | A display or an input of a path, read-only: what matches it and where it goes. |
| `src/page/` | The page: `layout.rs` lays the document out as boxes, lines and text, `draw.rs` draws a window on it, `colors.rs` names the role of each element, and `mod.rs` holds the highlight, the scroll and the moves. |
| `src/words.rs` | What the page says on screen: every string of more than one word the page, its parts and its messages show, each fact in one line and each key in brackets, with a comment on each that says what it is for and where it shows. `make strings-check` holds the file to the rules of [vtium's page on words](https://github.com/vtium/vtium/blob/main/docs/contributing/strings.md). |
| `src/edit/` | The editing: NEW PATH's keys and revising a path (`new_path.rs`), a terminal's card and its list box (`card.rs`), the part makers (`makers.rs`) and their pickers (`pickers.rs`), a part's label and narrowing choices (`labels.rs`), and `plan.rs`, which turns the paths back into vtium.conf's display groups, rules and labels, so a configuration that changed nothing writes nothing. Its words are in its own `words.rs`, which `make strings-check` holds to the same rules. |

## Bounds

| Bound | Limit | Past it |
|---|---|---|
| A box's natural width in `src/page/layout.rs` | 30 characters of text | The box's text is cut with `…` |
| The rows of the other inputs' list | the viewer's rows less three | The list ends with a line that counts the inputs it leaves out |
| A message | one line at 80 columns | `words.rs`'s test fails; a longer text goes behind F1 |

`cargo nextest run -p vtium-config-tab-flow` runs the crate's tests. They draw each screen at 100×30 and 80×25 on the screen map's machine, on the large machine and on the mock-up catalog's six example pages. They also press every key of the tab's nodes on both machines, and drive the editing (`tests/edit.rs`) and the levels over the page (`tests/levels.rs`). The text of each screen is kept under `tests/snapshots/`, and `VTIUM_CONFIG_BLESS=1` writes the snapshots again.

References:
- ADR-1206 D9: each tab is a crate that implements the `Tab` trait, and the shell holds the tabs as trait objects.
- ADR-1206 D2 and D4: a tab's update returns commands, its view draws from the model, and update and view share one layout function.
- ADR-1206 D10: every screen at 100×30 and 80×25, readable on a large machine and without color.
- ADR-1403 D7: the Flow view, its three sections, its boxes, lines, colors and keys.
- ADR-1403 D11, "The frame" and "The keys that change": the page in the viewer. The Flow page has no keys of its own for the File menu's items: `r`, `n`, `v` and `o` are gone, and the File menu holds them.
- ADR-1403 D7 and ADR-1206 D8: a terminal card's lines open the list box.
- ADR-1513 D4: the rebuilt TUI's tabs are crates of their own.
