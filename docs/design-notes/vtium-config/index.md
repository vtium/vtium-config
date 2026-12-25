# vtium-config in use

This book follows one person using the full-screen tool that `vtium config tui` opens, from the first run to a live macro. The screens show the version in development for 0.1.0-alpha.18.

The book test compares the screens named in the [chapter macros](https://github.com/vtium/vtium/blob/main/tools/tui-review/README.md) with the text in all eleven chapters. Other examples need a separate review when the interface changes.

## Where the book comes from

The screens are vtium-config's own text. Each chapter's screens come from a macro, a short script of keys and checks in the format that [ADR-1208](https://github.com/vtium/vtium/blob/main/docs/architecture/font/ADR-1208-vtium-config-s-tui-plays-macros-short-scripts-of-keys-and-checks-in-a-subset-of-vhs-s-tape-format-on-a-scratch-copy-unless-a-live-run-is-asked-for-and-allowed.md) sets. A small program plays the macro through the TUI's real update loop and tabs, on a fixture machine held in memory, and saves the screen at each screenshot step. Nobody types or adjusts a screen by hand. Where the fixture machine cannot reach a screen, such as a font being installed, the chapter shows one of the TUI's screen baselines and says so under the block.

The book follows the records that decide what the TUI does:

- [ADR-1403](https://github.com/vtium/vtium/blob/main/docs/architecture/platform/ADR-1403-vtium-conf-holds-the-configuration-as-one-flow-from-the-displays-to-the-input-devices-and-vtium-config-draws-it.md) D8 and D11: the configuration as one document, Save, and the frame;
- [ADR-1205](https://github.com/vtium/vtium/blob/main/docs/architecture/font/ADR-1205-a-look-is-assembled-from-the-active-resources-and-a-resource-can-be-activated-only-from-a-root-owned-folder-on-a-filesystem-that-stays-mounted.md) D2 and D4: the Fonts tab's tree, and fonts that a configuration uses but has not activated;
- [ADR-1206](https://github.com/vtium/vtium/blob/main/docs/architecture/font/ADR-1206-vtium-config-s-tui-draws-through-ratatui-s-core-and-widgets-over-its-own-terminal-layer-and-each-tab-is-a-module-that-one-navigation-module-and-one-update-loop-connect.md): how the TUI's code builds the screens;
- [ADR-1208](https://github.com/vtium/vtium/blob/main/docs/architecture/font/ADR-1208-vtium-config-s-tui-plays-macros-short-scripts-of-keys-and-checks-in-a-subset-of-vhs-s-tape-format-on-a-scratch-copy-unless-a-live-run-is-asked-for-and-allowed.md): the macro player, and the fix that each problem offers;
- [ADR-1304](https://github.com/vtium/vtium/blob/main/docs/architecture/render/ADR-1304-vtium-s-frame-filters-are-built-in-and-a-vtlook-file-chooses-them-and-sets-their-parameters.md): the shader filters, which [chapter 5](05-looks-and-effects.md) shows, the planned ones among them.

Where the book and the code differ, the code is what the TUI does.

## How to read a screen

Each screen is a text block of 100×30 characters, the size vtium-config is designed for, and a chapter that shows the smaller size draws it at 80×25. The rows are the TUI's text with the spaces at their ends taken off. A text block cannot show bold, underline, color or a highlight. So the line under each block names the letters drawn bold and underlined and the highlighted rows, where the keys that reached the screen make them known. The top row's Alt letters are the same on every screen: F, A, n, E, L, o, S and H, for File, Actions and the six tabs.

The fixture machine runs no font helper, the program that draws fonts and pictures for vtium-config. So a preview shows only its written form. The Fonts tab's sample characters box stays empty, and a caption says that the terminal shows no pictures. The Looks tab's preview shows the sample screen's text, whose prompt names a machine called desk.

Every key a screen names for pressing is written in brackets, as `[Ctrl+S] Save`. The action bar along the bottom draws each action as its key and its label, and a click on either does what the key does. Where the row cannot hold every action, its last button is `[.] More`, which opens the rest as a small menu.

## The person and the machine

One person uses vtium-config on padnoir, a laptop. Its display is the built-in panel, eDP-1, and its HDMI-A-1 connector has nothing plugged in. Its inputs are the AT Translated Set 2 keyboard, a SynPS/2 Synaptics TouchPad, the ThinkPad Extra Buttons and a power button. vtium-config runs on padnoir's console, which is a vtium console, so Use can apply a look to it.

The machine's fonts are few, so each one shows a case:

- DejaVu Sans Mono, a system font that is active;
- Terminus, in `ter-u16n.otb`, installed and trusted but not active;
- Noto Color Emoji, in `/usr/local/share/fonts`, which fails the trust rule because the file belongs to user 1000 and not to root;
- Cullet Mono, vtium's own font, active because the vtium-fonts package lists it;
- Mine, a font in the person's own folder, `~/.local/share/fonts`;
- vtium built-in, the one font built into vtium, which its lists name `vtium-builtin`.

The person keeps one configuration, padnoir, from chapter to chapter, and [chapter 9](09-history-and-configurations.md) adds travel and kiosk-test beside it. Each chapter opens with the line "Where this chapter starts:" and closes with "Where it leaves you:", so it can be read on its own. The top row's facts and History's entries carry from one chapter to the next.

## Contents

| | Chapter | What the person does | The top row at its end |
|---|---|---|---|
| 1 | [Opening vtium-config on a first run](01-first-run.md) | runs vtium-config for the first time and meets the frame, the Problems screen, the tabs with the Fonts tab's tree, and the menus | `padnoir · 3 problems` |
| 2 | [Choosing a font and its size](02-font-and-size.md) | browses the fonts' tree, sets My-Look to 11 pt, undoes and redoes it, and uses the look on the console, with 10 s to keep it | `padnoir ● 1 not saved · 3 problems` |
| 3 | [Saving, and what Save shows](03-saving.md) | comes back to the change, reads Show changes and Save's review, and saves | `padnoir · 3 problems`, 11 pt saved |
| 4 | [When the file changed on disk](04-changed-on-disk.md) | saves 12 pt over a file that root has changed by hand, and History keeps root's file | `padnoir · 3 problems`, 12 pt saved |
| 5 | [Looks and effects](05-looks-and-effects.md) | reads the Looks tab's lists and the Effects tab, makes the look Evening, and saves | `padnoir · 3 problems` |
| 6 | [Wiring displays and inputs in Flow](06-flow.md) | gives console VT 1 and adds a second terminal, work, on VT 2, and saves | `padnoir · 3 problems` |
| 7 | [Settings](07-settings.md) | changes a setting and edits the text by hand, then reverts both | `padnoir · 3 problems` |
| 8 | [Finding things](08-finding-things.md) | filters lists with `?`, finds with Ctrl+F, and reads F1 and the Help tab | `padnoir · 3 problems` |
| 9 | [History and several configurations](09-history-and-configurations.md) | views and uses an earlier version, makes kiosk-test and travel, and deletes kiosk-test | `padnoir · 3 problems` |
| 10 | [Problems and fonts not yet active](10-problems-and-fonts.md) | goes through the Problems screen and activates the font My-Look was missing, and saves | `padnoir · 2 problems` |
| 11 | [The macro player and live runs](11-macros.md) | rehearses a macro on a scratch copy, then plays it live to set 11 pt again | `padnoir · 2 problems`, 11 pt saved |

Later, each chapter will carry the macro that plays it, so that the real screens can be set beside the book's for review.
