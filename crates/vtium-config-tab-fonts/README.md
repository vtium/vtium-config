# vtium-config-tab-fonts

The Fonts tab in `vtium config` manages the families that a font set can use. [Configure vtium](https://github.com/vtium/vtium/blob/main/docs/configure.md) describes the keys and the settings file.

**Organize by** cycles through Family, Writing system and the two orders that nest one inside the other. Each group refers to the same family row. For example, activating a family under Greek also updates its row under Outline. Press Enter on a family to see its styles and the looks that use it. Press `s` to switch between a terminal sample and a sample for the highlighted group. The same font shows Greek under either order of Greek and Outline.

Space changes a family's activation in the draft. A font from the user's own folder needs a system copy when the user saves. Open **File types** to work on individual styles, or **Active fonts** in that tree to see where each activation came from. Press `a` on an active family or style to choose a font set and a role. Looks opens the form with that font selected.

Press `h` to move a family to **Hidden fonts**. That list stays flat in all four views. Hiding changes the user's preferences and leaves activation and the draft alone. Reserved families stay visible. The picker in Looks can show hidden families with Ctrl+A.

The tab implements vtium-config-widgets' `Tab` trait over vtium-config-core's shared state, action and commands. It implements `Searchable` for the shell's Ctrl+F search, and keeps the matches the shell hands it. It draws only into the viewer the frame gives it and reads the shared state only. A change is a command that the shell's one change function makes and records as one step, which Undo takes back. The tab depends on no other tab's crate and not on the shell.

The file tree comes from the font helper's description of each file. The tab keeps the tree while the list of files stays the same. Moving through the list and searching read no folders.

| Path | What it is |
|---|---|
| `src/lib.rs` | The tab's state, its nodes of the interface tree, its draw, its action bar and its labels. Its F1 text, its items for Find, and the search it is handed. The font a system install acts on, and what the picture shows. |
| `src/text.rs` | One row per family, with its state, properties and writing systems. |
| `src/add.rs` | The font set and role that Looks opens for an active font. |
| `src/card.rs` | A font's card: its lines, the list of the looks under it, and the pick that `[u]` makes, with the one question of a font in the home folder. |
| `src/act.rs` | Keys and clicks for grouping, hiding, moving, showing a sample and changing activation. |
| `src/tree.rs` | The tree: each font's place in it, the layout of the fonts found, laid out once for each change of them, and the rows a key shows, from one walk that steps over each closed node. |
| `src/states.rs` | Every font the tab lists with its state, its users, the fields the search matches and an active font's source, the places of Active fonts, and each node's counts, built once for each change. |
| `src/active.rs` | Where an active font's activation comes from, and the path a row under Active fonts shows. |
| `src/list.rs` | The group headings, families, file tree and hidden list. |
| `src/facts.rs` | The highlighted row's facts beside the list, which F1 opens uncut. |
| `src/detail.rs` | A font's full detail, each fact wrapped under its label. |
| `src/layout.rs` | Where the list, the picture, the rule and the facts go in the viewer. |
| `src/cards.rs` | The terminal and specialty samples, sentence cards, and count of scripts that do not fit. |
| `src/words.rs` | What the tab says on screen: every string of more than one word the tab shows, each with a comment that says what it is for and where it shows. `make strings-check` holds the file to the rules of [vtium's page on words](https://github.com/vtium/vtium/blob/main/docs/contributing/strings.md). |
| `tests/screens.rs` | Each screen at 100×30 and 80×25, on the screen map's machine and on a large one, with and without color. The snapshots are under `tests/snapshots/`. |
| `tests/drive.rs` | Navigation, activation, the preview, search, details, clicks, F1 and Find. |
| `tests/add_to_set.rs` | The choices of set and role. |
| `tests/cards.rs` | The terminal and specialty samples in both orders, with and without pictures. |
| `tests/caption.rs` | The line under the picture, such as how the font makes superscripts. |
| `tests/fresh.rs` | Activate needed fonts on a fresh machine, where vtium and vtium-fonts were just installed: afterwards no problem is left. |
| `tests/active.rs` | Active fonts: every active font with its source, the divider, the draft's activation joining it and Space's deactivation leaving it as one change, Space refused on the category itself, a package's font, a font of your own the draft installs, the screens at both sizes, and the large machine's active fonts opened without the tree being laid out again. |
| `tests/text.rs` | All four orders, hidden and reserved families, the family card and the file tree. |
| `tests/tree.rs` | The tree: its nodes and their keys, Space at a family, at a style and on a group, a family's row, the search with its matches' nodes open, the families' screen, and the large machine's tree opened, filtered and changed without being laid out again. |

## Bounds

| Bound | Limit | Past it |
|---|---|---|
| The facts' width | 36 hundredths of the viewer, from 26 to 40 columns | A fact is cut with `…`, and F1 shows it whole |
| The list's mark column | 28 columns on a list of 56 columns and more, 24 on a narrower one | A mark takes its short form, and a name or a family's styles are cut with `…`, which the facts show whole |
| The picture's height | Two fifths of the viewer at 16 rows or more | The list takes the rows |
| A font's users named in its facts | 3, then a count of the rest | The detail names every user |

`cargo test -p vtium-config-tab-fonts` runs the crate's tests. `VTIUM_CONFIG_BLESS=1 cargo test -p vtium-config-tab-fonts --test screens` writes the screens' snapshots again.

References:
- ADR-1206 D9: each tab is a crate of its own that implements the `Tab` trait and the opt-in traits of the behaviours it offers.
- ADR-1206 D2 and D4: a tab's update returns commands, and its view draws from the shared state without changing it.
- ADR-1206 D10: the screens at 100×30 and 80×25, on a large machine too, and without color.
- ADR-1403 D11, "The tabs' layouts": the facts beside the list, and the picture under it.
- ADR-1403 D11, "Fonts the configuration uses but has not activated": the marks, Activate needed fonts and its count.
- ADR-1205 D2: the tree, and Space at a family or a single style.
- ADR-1403 D11, "The tabs' layouts", the Fonts bullet, note of 2026-11-28, evening: Active fonts, its divider, its rows' sources, and Space there.
- ADR-1205 D4: the five states, and fonts turned off on purpose.
- ADR-1513 D4: the rebuilt TUI's tabs live in crates of their own.
- The UI spec's fonts and looks (docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md), decision 7 and "The screens": the fonts for text first, the tree by file type as a filter, and a font's card.
