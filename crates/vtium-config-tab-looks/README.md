# vtium-config-tab-looks

This crate holds the Looks tab of vtium-config's TUI, the full-screen program that `vtium config` opens in a terminal. A look puts together what the console draws with: a font set and its size, a color scheme, a vtlook that holds the frame's filters, and a pointer theme.

The tab's list holds the looks, then the font sets, the color schemes and the pointer themes, each group under its heading. The looks are vtium's three built-in looks first, `default`, `vt-console` and `builtin`, each marked built in, then the open configuration's own looks. The tab opens with the first of the configuration's own looks highlighted. A `[look default]` section, or one with another built-in look's name, shows as that look adjusted, because such a section only sets keys on top of the built-in look. A built-in look is never deleted or renamed, and `[c] Copy` on any look makes a look of the person's own with every key it sets. A look whose font set names a CJK layer with no `unifont` layer after it carries a mark in its row. F1 says how to complete the stack, and the look still installs. A look's card ends with its smallest character cell, its `min-cell`. Left and Right step through the usual cells, and Enter lets the person type `any` or a size such as `8x16`. Beside the list sits the highlighted look's card, which sums up its lines and its fonts above the preview. Where the terminal shows kitty graphics, a vtium console included, the preview is a picture of a sample screen drawn with the look. The picture uses the look's font set and size, its color scheme's colors, and its vtlook. The picture fills the preview's box, so the scheme's own background surrounds the sample. A font set's preview is drawn the same way, with vtium.conf's scheme and vtlook. In a vtium console that shows no pictures, or at an automatic size, the box holds the sample in the console's own font instead. On a font set, a color scheme or a pointer theme, the same place shows the facts that its detail lists. Under a pointer theme's facts, the preview's box holds a picture of five of its pointers, which the font helper draws at the console's pointer size. Where this terminal shows no pictures, the box names each of them in words. Enter opens a look's card, and Enter on a card line opens that line's choices in the list box under it. Left and Right step a line to the choice before or after it. On a card, `[>]` and `[<]` open the next and the previous look's card on the same line. A person can then set one line on each look in turn. The size list names the character cell of each size that a bitmap font draws, and the grid that cell gives on the first display. On the list, the bar names what `[n]` makes: `[n] New look` on a look and `[n] New font set` on a font set. A look whose fonts are not all active says so in its own row, and its card offers `[A] Activate` for the fonts that can be activated. A look's card and a font set's detail that show a problem also offer `[f] Fix`, which plays the problem's fix from vtium-config-core's fixes table. The tab answers that fix through the `Tab` trait's `fix`. Fonts that are installed and trusted but not active come first, then a font that is not installed, then a font that fails the trust rule. `?` filters the list by name.

On a color scheme, `[n] New` makes a scheme of the person's own from legacy's colors, and `[c] Copy` makes one from the highlighted scheme's colors. Each lets the person type the name, with a free one offered. `[e] Edit` opens the editor on a scheme of the person's own, and on a built-in or shipped scheme makes a copy first. `[F2] Rename` moves the scheme and every `palette` line that names it to the new name, and `[r] Remove` asks once, naming the looks that use it. Each act is one change, and New, Copy and Rename activate the new scheme in the same change, because vtium draws a palette file only while the batch holds it. Space switches the activation of a scheme, one that only the document adds included. A scheme of the person's own is a palette file in `/etc/vtium/palettes`, which Save installs, and the list shows the schemes the document adds or removes before Save. The editor (`src/schemes/editor.rs`) sets the 16 colors, the foreground, the background, the cursor and the selection, each shown with its swatch and its value. Enter picks a color from a list box of the scheme's own colors, `#` types it as hex, and each color kept is one change. It writes the scheme's whole text with vtium-config-core's `schemes::edited`, which keeps the comment lines at its head.

The tab implements vtium-config-widgets' `Tab` trait over vtium-config-core's shared state, action and commands. It also implements `Searchable` for the shell's `?` search, which hands the tab its matches, and the choices trait for each card line's list box. It draws only into the viewer the frame gives it and reads the shared state only. Each change is one command. The shell's one change function makes it, writes the draft, and records it as one step that Undo takes back. The tab depends on no other tab's crate and not on the shell.

vtium-config-core lists the fonts each look uses and judges each one against the batch, the list of active resources. `src/missing.rs` hands that walk the batch the shared state holds. It walks again only after the document, the fonts found or the batch change. No key that moves the highlight reads a folder.

The crate forbids unsafe code and denies the lints that find a panic: unchecked indexing, and `unwrap`, `expect`, `panic!`, `unreachable!` and `todo!`.

| Path | What it is |
|---|---|
| `src/lib.rs` | The tab's state, its nodes of the interface tree, its preview, its F1 text, its items for Find, and every item's name for the shell's search. |
| `src/act.rs` | What each action does on the list and among a kept filter's matches, on a card and its list boxes, and on a detail, with the clicks on each. |
| `src/list.rs` | The looks as vtium.conf holds them, the list's items in their four groups, and the pane at the left. |
| `src/card.rs` | A look's lines, what each shows, each line's choices through the choices trait, and the change a pick, a step or a new name makes. |
| `src/sizes.rs` | The sizes a look's text font supplies: the usual sizes for a font that draws at any size, and the sizes that draw a bitmap font's strikes, each with its character cell. |
| `src/resources.rs` | The details of a font set, a color scheme and a pointer theme, a resource's mark, and Space on a color scheme file or a pointer theme. |
| `src/schemes.rs` | Whether a color scheme is built in, shipped or the person's own, its colors as the document gives them, the schemes only the document adds, a scheme's mark, the names it can take, and the lines of vtium.conf that name it. |
| `src/drawn.rs` | The colors of the color scheme and the vtlook that the preview's picture draws a look or a font set with. |
| `src/missing.rs` | The fonts each look uses with their states, a card's fonts by role, what a look still misses, Activate for one look, and the fix a card or a font set's detail answers. |
| `src/view.rs` | The screens, where each part went for clicks, F1's text and Find's items. |
| `src/draw.rs` | Where the list, the rule, the card, the preview's box and the line under it go, and the helpers that write text. |
| `src/words.rs` | What the tab says on screen outside its forms and the color scheme editor: the list's headings, the card's lines, the marks, the details and the previews' titles. `src/forms/words.rs` holds the forms' and questions' words, and `src/schemes/words.rs` the editor's. `make strings-check` holds each to the rules for strings on screen. |
| `src/forms/` | The forms the second half of this tab adds: a new look, the new font set's form, removals and their questions, and a color scheme's New, Copy, Edit, Rename and Remove in `scheme.rs`, with their screens in `scheme_screens.rs`. |
| `tests/screens.rs` | Each screen at 100×30 and 80×25, on the screen map's machine and on a large one, with and without color. The snapshots are under `tests/snapshots/`. |
| `tests/drive.rs` | The tab driven through its `Tab` methods: every row of its nodes, each line's list box, a bitmap font's sizes, Activate, the keys, the search, F1, Find and the clicks. |
| `tests/forms.rs` | The forms and questions driven through the tab's `Tab` methods: a new look, the new font set's form and the removals. |
| `tests/form_screens.rs` | The forms' screens at 100×30 and 80×25, on both machines. |
| `tests/fixes.rs` | `[f] Fix` on a look's card and a font set's detail: the fix each answers while it shows a problem, and none where it shows none. |
| `tests/builtin_looks.rs` | The built-in looks first in the list and marked so, a `[look default]` section shown as adjusting the built-in look, neither delete nor rename on one, Copy, the mark of a partial layer stack, and the card's `min-cell` line. |
| `tests/pointers.rs` | A highlighted pointer theme's card: the box for the picture of its pointers, the font helper's step, and the words where this terminal shows no pictures. |
| `tests/caption.rs` | The line under the preview's box. |
| `tests/picture.rs` | The preview as a picture drawn with the look, in a vtium console and elsewhere: the font helper's steps, the look's colors filling the box, the picture following the draft, and the text form where this terminal shows no pictures. |
| `tests/schemes.rs` | A color scheme's New, Copy, Edit, Rename and Remove: each one change that Undo takes back, the refused names, Remove's question, Edit's copy of a shipped scheme, and the card's color scheme line. |
| `tests/scheme_screens.rs` | The screens of a color scheme's forms at 100×30 and 80×25, on both machines, with and without color. |

## Bounds

| Bound | Limit | Past it |
|---|---|---|
| `LIST_WIDTH` in `src/draw.rs` | 34 columns at 100 columns and more, else a third of the viewer and at least 24 | A name is cut with `…` |
| `CARD_ROWS` in `src/draw.rs` | 10 rows for the card or the facts beside the list | The preview starts below them, and a viewer too short for its box shows none |
| `USUAL` in `src/sizes.rs` | 15 sizes from 6 to 32 points for a font that draws at any size | A size the look sets outside them is listed as the look's own |
| `DPI` in `src/sizes.rs` | 96 dots per inch where vtium.conf sets no `display-dpi` | A bitmap font's sizes are worked out at that density |
| `free` in `src/schemes.rs` | An offered scheme name's base is cut to 56 characters | The name with `-2` and on after it stays within the 64 characters a scheme's name may have |

`cargo test -p vtium-config-tab-looks` runs the crate's tests. `VTIUM_CONFIG_BLESS=1 cargo test -p vtium-config-tab-looks --test screens` writes the screens' snapshots again.

References:
- ADR-1206 D9: each tab is a crate of its own that implements the `Tab` trait and the opt-in traits of the behaviours it offers.
- ADR-1206 D2 and D4: a tab's update returns commands, and its view draws from the shared state without changing it.
- ADR-1206 D8: the list box under a line with choices, its choices given through the choices trait.
- ADR-1206 D10: the screens at 100×30 and 80×25, on a large machine too, and without color.
- ADR-1403 D11: the Looks tab's card beside the list, the list box, F1, the search on `?`, and the fonts a configuration uses but has not activated.
- ADR-1403 D11, "The tabs' layouts": the Looks bullet's notes on color schemes and on a pointer theme's card.
- ADR-1403 D11, "Problems and their fixes": `[f] Fix` on a look's card and a font set's detail.
- ADR-1204 D16: the built-in looks listed first, their protected names, Copy, and the mark of a partial layer stack.
- ADR-1304 D7: `min-cell`, which a look's card edits.
- ADR-1205 D10: a color scheme of the person's own is a palette file in the administrator's folder, and its name follows the rule for a vtlook's.
- ADR-1205 D4, D6 and D7: how a look is assembled from active resources, and the sizes its fonts supply.
- ADR-1513 D4: the rebuilt TUI's tabs live in crates of their own.
