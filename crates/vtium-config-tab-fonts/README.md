# vtium-config-tab-fonts

This crate holds the Fonts tab of vtium-config's TUI, the full-screen program that `vtium config` opens in a terminal. The tab opens on the fonts for text: the fonts that can fill a look's text role, whose face holds every printable ASCII character. It shows one row for each family, as the font picker lists the families, with the monospaced families first. Each row gives the family's state in the picker's one word, such as `ready`, `not active` or `in your home folder`, and the sample under the list draws the highlighted family. Enter on a family opens the font's card: its styles, its state in one sentence, the looks that use it, and the sample. `[u] Use in a look` lists the looks with the console's look first, and Enter gives the highlighted look the font through the same pick as `vtium-config look set --font`. vtium-config uses a font set that holds the font, or makes one, and activates the font's files, as one change. A font in the person's home folder asks first: "Install NAME for everyone when you save?" The yes installs the font for everyone in the same change. `[f] Files` shows the family in the tree by file type.

The filter's choice File types lists the fonts found on this system as a tree. The first level is Bitmap or Outline. The second is the class, such as Monospace, Sans serif, Serif, Symbols and glyphs, or Console fonts (PSF). The third is the family, such as Noto Sans Mono or Terminus, and the fourth holds the family's styles, each a file. vtium-config-core's `found::families` places each file from what the font helper said of it. The fonts built into vtium sit under Bitmap in a class of their own. A font that a font set names and no file is installed for sits at the first level, under Not installed. Below a divider, as Settings draws the one before Changed settings, the tree ends in Active fonts. It lists every font the configuration presents to vtium a second time: the fonts built into vtium first, then each family with its active styles. Each row names where its activation comes from, such as `● batch.conf`, `● vtium-fonts.conf` for a package's list, `● built into vtium`, or `● not saved` for a font that only the changes not saved activate. Active fonts stays closed until the person opens it, and it follows the draft, so a font activated or deactivated anywhere joins or leaves it at once.

Each font's row shows its style, its file's name and one mark, the same words every screen of vtium-config gives a font: `● active`, `○ not active`, `○ turned off on purpose`, `○ not active · fails trust`, `not usable yet` or `✗ missing`. The font that the console draws now says so in place of its mark, as `● the console draws it`. The words carry the meaning, so the marks read the same without color. A family's row shows its fonts' shared mark, or how many are active, as `○ 3 of 12 active`, then the look that uses it, its styles and its count of files. A class or Bitmap and Outline count their fonts and the active ones. The highlighted font's facts sit beside the list: its file, folder, kind, coverage, sizes, state, trust, where its activation comes from and the looks that use it. The picture of the console sits under the list.

Bitmap and Outline open by default, and every class and family stays closed until the person opens it, so a machine with a thousand fonts first shows a few rows. Enter or Right opens a node, and Left or Esc closes it, or the one the highlighted row is in. A filter line keeps every font, or one kind, group or script. The shell's `?` search filters the list by a font's family and its file's name, and shows each match with every node over it open. Active fonts stays as the person left it. Space activates or deactivates a family or one style as one change. On a family it acts on every file that passes the trust rule, and it asks first when a look uses a font it would deactivate. On Bitmap, Outline or a class Space does nothing, so a font set never takes in every font of a kind, and the action bar does not offer it there. On a font built into vtium, Space changes nothing and says that the font cannot be turned off, and the action bar offers it there as `[Space] Why`. Some fonts the configuration uses may be installed and trusted but not active. Then the list's first item and the action bar's `[A] Activate needed fonts (3)` activate them all as one change. Fonts turned off on purpose stay off, and the message names them apart. Under Active fonts, Space deactivates a style or a family as one change, as it does in the tree. The facts there say what changes a font's activation. A package's font is turned off with a `-` line in batch.conf, and its whole list with an empty file of the list's name in `/etc/vtium/batch.d`. Enter opens a font's full detail, where Enter on a font of your own starts its install as a system font. The tab sends no font to the console: a font reaches it through a look that the Looks tab uses.

The tab implements vtium-config-widgets' `Tab` trait over vtium-config-core's shared state, action and commands. It implements `Searchable` for the shell's `?` search, and keeps the matches the shell hands it. It draws only into the viewer the frame gives it and reads the shared state only. A change is a command that the shell's one change function makes and records as one step, which Undo takes back. The tab depends on no other tab's crate and not on the shell.

The tab lays out the tree once for each change of the fonts found. It works out every font's state and each node's counts once for each change of the document or of the fonts found. It reads the states from the shared state's walk of the fonts in use and its batch. A key that moves, opens a node, filters or searches reads no folder and lays out nothing again. So a list of thousands of fonts filters as you type on a small machine too. The tab reads keys, clicks, font files' names and what the font helper says of them. The crate forbids unsafe code and denies the lints that find a panic: unchecked indexing, and `unwrap`, `expect`, `panic!`, `unreachable!` and `todo!`.

| Path | What it is |
|---|---|
| `src/lib.rs` | The tab's state, its nodes of the interface tree, its draw, its action bar and its labels. Its F1 text, its items for Find, and the search it is handed. The font a system install acts on, and what the picture shows. |
| `src/text.rs` | The fonts for text: one row for each family that can fill a look's text role, the monospaced first, each with its state in one word. |
| `src/card.rs` | A font's card: its lines, the list of the looks under it, and the pick that `[u]` makes, with the one question of a font in the home folder. |
| `src/act.rs` | What each action does: the moves, Enter, Right, Left and Esc on the tree, Space at a family or a style, Activate needed fonts and `p`. The list box of the filters, the detail's keys, a click, and Find's request to highlight a font. |
| `src/tree.rs` | The tree: each font's place in it, the layout of the fonts found, laid out once for each change of them, and the rows a key shows, from one walk that steps over each closed node. |
| `src/states.rs` | Every font the tab lists with its state, its users, the fields the search matches and an active font's source, the places of Active fonts, and each node's counts, built once for each change. |
| `src/active.rs` | Where an active font's activation comes from, and the path a row under Active fonts shows. |
| `src/list.rs` | The list: the filter line, the configuration's own row, and each node's and font's row. |
| `src/facts.rs` | The highlighted row's facts beside the list, which F1 opens uncut. |
| `src/detail.rs` | A font's full detail, each fact wrapped under its label. |
| `src/layout.rs` | Where the list, the picture, the rule and the facts go in the viewer. |
| `src/cards.rs` | The sample region's cards: the sample characters card, then a card for each script the highlighted font covers beyond Latin, Greek and Cyrillic, side by side as the width allows, and the count of the scripts left out. |
| `src/words.rs` | What the tab says on screen: every string of more than one word the tab shows, each with a comment that says what it is for and where it shows. `make strings-check` holds the file to the rules of docs/contributing/strings.md. |
| `tests/screens.rs` | Each screen at 100×30 and 80×25, on the screen map's machine and on a large one, with and without color. The snapshots are under `tests/snapshots/`. |
| `tests/drive.rs` | The tab driven through its `Tab` methods: every row of its nodes, Space, Activate needed fonts, the bar's labels, that `t` sends nothing, `p` and the preview, and the mark of the font the console draws. The filters, the shell's search, the detail, the clicks, F1, Find, and no folder read on a key. |
| `tests/caption.rs` | The line under the picture, such as how the font makes superscripts. |
| `tests/fresh.rs` | Activate needed fonts on a fresh machine, where vtium and vtium-fonts were just installed: afterwards no problem is left. |
| `tests/active.rs` | Active fonts: every active font with its source, the divider, the draft's activation joining it and Space's deactivation leaving it as one change, Space refused on the category itself, a package's font, a font of your own the draft installs, the screens at both sizes, and the large machine's active fonts opened without the tree being laid out again. |
| `tests/text.rs` | The fonts for text, the monospaced first, a family's card, the pick that `[u]` makes for the console's look, the one question of a font in the home folder, and `[f]` Files. |
| `tests/tree.rs` | The tree: its nodes and their keys, Space at a family, at a style and on a group, a family's row, the search with its matches' nodes open, the families' screen, and the large machine's tree opened, filtered and changed without being laid out again. |

## Bounds

| Bound | Limit | Past it |
|---|---|---|
| The facts' width | 36 hundredths of the viewer, from 26 to 40 columns | A fact is cut with `…`, and F1 shows it whole |
| The list's mark column | 28 columns on a list of 56 columns and more, 24 on a narrower one | A mark takes its short form, and a name or a family's styles are cut with `…`, which the facts show whole |
| The picture's height | Two fifths of the viewer, at most 13 rows, on a viewer of 16 rows and more | The list takes the rows |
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
