# vtium-config-widgets

This crate connects the configuration screens to [vtium-widgets](https://github.com/vtium/vtium/blob/main/crates/vtium-widgets/README.md). It holds the frame, the `Tab` trait, the color roles, the interface tree and the key table. The table supplies the buttons in the action bar and the tree names the fields each screen can search.

The shell, the tab crates, vtium-config-core and vtium-config use this crate. It also exports the shared widgets these callers use.

| Path | What it is |
|---|---|
| `src/lib.rs` | The crate's lints and its modules. |
| `src/color.rs` | The shared styles the screens use and the section colors the tests check. |
| `src/tab/` | The seams between the rebuilt TUI's shell and its six tabs. `Tab` is the trait every tab implements: its name, its Alt letter, its node of the interface tree, its draw and its update are required, and the key line, the action bar's buttons, the items it adds to the Actions menu, F1's full text, Find's items and its search have defaults. A searchable tab implements `TabSearch` to identify its screen and `Searchable` to supply its fields. `open_list` reads the fields for a list box from the interface tree. `find` searches across the tabs. The hook `fix` returns the fix of the problem the open screen shows, so the bar offers `[f] Fix` there, and its default returns none. The shared state names the type of a preview and of a fix through the traits `Previews` and `Fixes`, which it implements once. The trait names the shared state, the action and the commands as type parameters, because the crate that defines them sits above this one. |
| `src/contract/` | The interface tree and the key table beside ADR-1403, compiled in. A node's rows come in order of priority, each with its key in the action bar's form, such as `Ctrl+S`, and a node names the fields its search matches. `text.rs` is generated: see below. |
| `src/words.rs` | The prompt for Find and the search hint that a tab gives its list box. `frame/words.rs` holds the top row's words. |
| `src/roles.rs` | The color roles. Every colored element of the rebuilt TUI is drawn through a named role, such as `menu-highlight` or `problems`, and one table gives each role today's look in the console's sixteen colors. Without color a role keeps only its bold, underline and reverse video. |
| `src/frame/` | The frame every screen shares, laid out with ratatui's Layout. The top row holds the File and Actions menus, the six tabs and the document's facts, which shorten on a narrow screen. Below the top row come the viewer, the rows of an open search, the message on the viewer's last row, and the action bar. The bar's buttons come from a node's rows, with `[.] More` last where they do not fit. `FrameLayout` returns the places a click hits, so update reads the places the view draws. |

## Bounds

| Bound | Limit | Past it |
|---|---|---|
| A node's rows in `src/contract/text.rs` | 65,535 rows in the key table, each named by a `u16` index | The generator refuses to write the tables |

`cargo test -p vtium-config-widgets` runs the crate's tests. vtium-config's scenario walk, in its `tests/scenarios/`, drives the rebuilt TUI through every key in every state.

The test `the_compiled_tables_match_the_tsvs` in `tests/contract.rs` reads ADR-1403's two tables and ADR-1407's command tree and its options, and fails when `src/contract/text.rs` differs from what they give. The command tree is vtium-config's commands, one node for each word a person types, and the command line walks it to find what to run. `VTIUM_CONFIG_BLESS=1 cargo test -p vtium-config-widgets --test contract` writes `text.rs` again.

`tests/keys_page.rs` writes the site's page of the TUI's screens and keys, `docs/reference/vtium-config-keys.md`, from the same two tables. It fails when the page differs from them, and `VTIUM_CONFIG_BLESS=1 cargo test -p vtium-config-widgets --test keys_page` writes the page again.

`tests/frame.rs` and `tests/menu.rs` draw the frame and the menus at 100×30 and 80×25, and compare them with the snapshots under `tests/snapshots/`. `VTIUM_CONFIG_BLESS=1 cargo test -p vtium-config-widgets --test frame --test menu` writes them again.

References:
- ADR-1513 D1: the split that made this crate, which moved the code without changing it.
- ADR-1513 D4: the rebuilt TUI's traits, compiled tables and shared components live in this crate.
- ADR-1206 D3: the compiled tables, the action bar's buttons from them, and the search component.
- ADR-1206 D4: the color roles and their table.
- ADR-1206 D8 and D9: the list box, and the `Tab`, `Searchable`, choices and `Fixes` traits with their defaults, the `fix` hook among them.
- ADR-1403 D11, "How the tables carry this section": the rows the rebuilt TUI adds, which the two tables carry as supported.
