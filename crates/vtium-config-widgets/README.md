# vtium-config-widgets

This crate holds the toolkit that vtium-config's TUI draws with. The TUI is the full-screen program that `vtium config` opens in a terminal, and ratatui lays out its screens. This crate turns ratatui's cells into the bytes that the TUI's loop writes, and measures text by the console's width rule. It names the sixteen colors the TUI draws in and the color roles drawn in them. It provides the `Tab` trait that joins the shell to each tab, the frame, the menus, the list box and the search row. It also decodes the keys, mouse reports and replies that the terminal sends.

The shell, vtium-config-tui, each tab crate, vtium-config-core and vtium-config depend on this crate. The crate depends on no other part of vtium-config. It needs only ratatui-core, vtium-term for the console's width rule, and vtium-font for the superscript and subscript that a style carries. So the toolkit builds and is tested without the configuration tool. Code that paints a picture of the console from rows of styled text can use it without the TUI.

The terminal's replies are untrusted input. The crate forbids unsafe code and denies the lints that find a panic: unchecked indexing, and `unwrap`, `expect`, `panic!`, `unreachable!` and `todo!`.

| Path | What it is |
|---|---|
| `src/lib.rs` | The crate's lints and its modules. |
| `src/backend.rs` | The Backend through which ratatui draws. It writes each cell as ECMA-48 cursor positions, SGR and text into a buffer of bytes, and follows the terminal's cursor by the console's width rule, so a character that ratatui and the console measure differently never shifts the rest of its row. |
| `src/canvas.rs` | A row of styled text, writing text on a row at a column, and fitting a name, a sentence or a list of words to the room a screen has for it. At 80×25 a long name is cut in the middle with `…`, and a long path at its start. |
| `src/color.rs` | The console's sixteen colors, named by SGR so the user's palette applies, without blue or bright blue for text. The styles a span carries, and `NO_COLOR`, under which the TUI draws no color at all. |
| `src/input.rs` | The decoder of what the terminal sends: keys as a terminal of the VT100 line sends them, mouse reports, and the replies to the TUI's requests. A sequence split across reads waits for its end, and a lone ESC is told apart from the start of a reply. |
| `src/tab/` | The seams between the rebuilt TUI's shell and its six tabs. `Tab` is the trait every tab implements: its name, its Alt letter, its node of the interface tree, its draw and its update are required, and the key line, the action bar's buttons, the items it adds to the Actions menu, F1's full text, Find's items and its search have defaults. A searchable tab implements `TabSearch` to identify its screen and `Searchable` to supply its fields. `open_list` reads the fields for a list box from the interface tree. `find` searches across the tabs. The hook `fix` returns the fix of the problem the open screen shows, so the bar offers `[f] Fix` there, and its default returns none. The shared state names the type of a preview and of a fix through the traits `Previews` and `Fixes`, which it implements once. The trait names the shared state, the action and the commands as type parameters, because the crate that defines them sits above this one. |
| `src/contract/` | The interface tree and the key table beside ADR-1403, compiled in. A node's rows come in order of priority, each with its key in the action bar's form, such as `Ctrl+S`, and a node names the fields its search matches. `text.rs` is generated: see below. |
| `src/words.rs` | The prompt for Find and the search hint that a tab gives its list box. `frame/words.rs` holds the top row's words and `search/words.rs` holds the help for the search pattern. |
| `src/paint.rs` | The shared painter writes styled runs, marks shortcut letters and clips text to the buffer. The frame gives it the styles for the screen. Menus, list boxes and the search row use the shared styles directly. `paint/words.rs` holds the counts of hidden rows. |
| `src/roles.rs` | The color roles. Every colored element of the rebuilt TUI is drawn through a named role, such as `menu-highlight` or `problems`, and one table gives each role today's look in the console's sixteen colors. Without color a role keeps only its bold, underline and reverse video. |
| `src/keys/` | The keys of the rebuilt TUI and the decoder that reads them. A key is a named key or a character with Ctrl, Alt and Shift. The decoder turns the terminal's bytes into keys, mouse reports and replies. |
| `src/search/` | The search row that a list's search and Find share, which Ctrl+F and `?` open: its entry, its syntax help and its keys. It reads each item's fields once, when the row opens, so each key typed filters what it read. |
| `src/list_box/` | The list box that a line with choices opens: its rows, its highlight, its own search, and the keys that move, pick and close. A line implements `Choices` to offer one. The caller supplies the search fields and the hint shown when choices scroll. An empty field list disables search. |
| `src/frame/` | The frame every screen shares, laid out with ratatui's Layout. The top row holds the File and Actions menus, the six tabs and the document's facts, which shorten on a narrow screen. Below the top row come the viewer, the rows of an open search, the message on the viewer's last row, and the action bar. The bar's buttons come from a node's rows, with `[.] More` last where they do not fit. `FrameLayout` returns the places a click hits, so update reads the places the view draws. |
| `src/menu/` | The menus as they are drawn: a menu that pulls down from its name, a submenu at the right of its item, and More's menu over the bar. It draws separators, check marks, item letters, the shortcut column, and greyed items with their reasons. A menu longer than the screen shows through a window that scrolls. `sheet.rs` draws a sheet's frame and its close mark. |

## Bounds

| Bound | Limit | Past it |
|---|---|---|
| `STRING_MAX` in `src/input.rs` | 4096 bytes of a DCS, OSC or APC string | The decoder drops the string |
| A node's rows in `src/contract/text.rs` | 65,535 rows in the key table, each named by a `u16` index | The generator refuses to write the tables |

`cargo test -p vtium-config-widgets` runs the crate's tests. vtium-config's scenario walk, in its `tests/scenarios/`, drives the rebuilt TUI through every key in every state.

The test `the_compiled_tables_match_the_tsvs` in `tests/contract.rs` reads ADR-1403's two tables and ADR-1407's command tree and its options, and fails when `src/contract/text.rs` differs from what they give. The command tree is vtium-config's commands, one node for each word a person types, and the command line walks it to find what to run. `VTIUM_CONFIG_BLESS=1 cargo test -p vtium-config-widgets --test contract` writes `text.rs` again.

`tests/keys_page.rs` writes the site's page of the TUI's screens and keys, `docs/reference/vtium-config-keys.md`, from the same two tables. It fails when the page differs from them, and `VTIUM_CONFIG_BLESS=1 cargo test -p vtium-config-widgets --test keys_page` writes the page again.

`tests/frame.rs` and `tests/menu.rs` draw the frame and the menus at 100×30 and 80×25, and compare them with the snapshots under `tests/snapshots/`. `VTIUM_CONFIG_BLESS=1 cargo test -p vtium-config-widgets --test frame --test menu` writes them again.

References:
- ADR-1206 D1: the TUI draws through ratatui's core over vtium-config's own Backend, and the console's width rule decides where the cursor goes.
- ADR-1206 D2: how the decoder tells the Esc key from the start of a reply.
- ADR-1403 D7: the sixteen colors, the shared list, and how a long name is cut at the smallest screen.
- ADR-1513 D1: the split that made this crate, which moved the code without changing it.
- ADR-1513 D4: the rebuilt TUI's traits, compiled tables and shared components live in this crate.
- ADR-1206 D3: the compiled tables, the action bar's buttons from them, and the search component.
- ADR-1206 D4: the color roles and their table.
- ADR-1206 D8 and D9: the list box, and the `Tab`, `Searchable`, choices and `Fixes` traits with their defaults, the `fix` hook among them.
- ADR-1403 D11, "How the tables carry this section": the rows the rebuilt TUI adds, which the two tables carry as supported.
