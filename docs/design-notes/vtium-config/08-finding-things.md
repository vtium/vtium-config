# Finding things

Where this chapter starts: padnoir is the file of 2026-11-28 11:30, with no change not saved: `padnoir · 4 problems`. My-Look draws at 12 pt, and History lists four versions.

vtium-config has four ways to find something. Ctrl+F searches the list in front of you, Find finds an item on any tab, F1 explains what is highlighted, and the Help tab lists every key. `?` does what Ctrl+F does. [ADR-1403](../../architecture/platform/ADR-1403-vtium-conf-holds-the-configuration-as-one-flow-from-the-displays-to-the-input-devices-and-vtium-config-draws-it.md) D11 decides all four.

## Ctrl+F searches a list

Ctrl+F opens one row stacked on the action bar, so the viewer gives up a single row and nothing covers the list. The entry sits at the left after the `?` prompt. The syntax help sits at the right, and ends with the fields this list matches. The patterns ignore case: `^mono` keeps what starts with "mono", `$vga` what ends with "vga", and `*mono` or plain `mono` what holds "mono" anywhere. Enter keeps the filter and returns to the list, and Esc, or Backspace on an empty entry, closes the row and clears it.

On the Fonts tab the search matches a font's family and its file name. The tab lists the fonts as a tree, and while the search filters it, every branch over a match opens. Here the person types `*mono`, and the two monospaced outline fonts and the font that a font set names but no file provides stay.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Show: All fonts ▾ · matching *mono              2 of 6 fonts │ Cullet Mono Regular
 ○ not all active · Activate needed fonts (1)                 │
 ▾ Outline                        2 fonts · 2 active          │ file    cullet-mono.otf
   ▾ Monospace                    2 fonts · 2 active          │ folder  /usr/share/vtium/fonts
     ▾ Cullet Mono                ● active · My-Look · Regula…│ kind    outline, monospaced, box d…
       Regular  cullet-mono.otf   ● active                    │ covers  Latin, Greek, Cyrillic
     ▾ DejaVu Sans Mono           ● active · Regular · 1 file │ sizes   any
       Regular  DejaVuSansMono.t… ● active                    │ state   ● active
 ▾ Not installed                  named by a font set         │ trust   trusted
   Symbols Nerd Font Mono         ✗ missing · My-Look         │ set by  the vtium-fonts package ac…
  ─────────────────────────────────────────────────────────── │ used by My-Look, Evening
 ▸ Active fonts                   2 fonts                     │
                                                              │ This terminal shows no pictures.
                                                              │
                                                              │
┌ sample characters ────────────────────────────────────────┐ │
│                                                           │ │
│                                                           │ │
│                                                           │ │
│                                                           │ │
│                                                           │ │
│                                                           │ │
│                                                           │ │
│                                                           │ │
└───────────────────────────────────────────────────────────┘ │
 ? *mono_                                     ^start  $end  *anywhere · case ignored · family, file
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Keep  [Esc] Clear  [Ctrl+F] Find                                             [Ctrl+C] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Fonts tab, and row 8, `Regular  cullet-mono.otf  ● active`, the first match, whose facts the right pane shows.*

When nothing matches, the list says so in one line and says how to go on.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Show: All fonts ▾ · matching $vga               0 of 6 fonts │ 5 fonts found
 ○ not all active · Activate needed fonts (1)                 │
 No font's family or file name matches $vga.                  │ A filter other than All fonts
 [Backspace] edits the pattern. [Esc] clears it.              │ leaves out each font the font
                                                              │ helper has not described.
                                                              │
                                                              │ [Enter] lists the filters
                                                              │
                                                              │
                                                              │
                                                              │
                                                              │
                                                              │
                                                              │
                                                              │
┌ sample characters ────────────────────────────────────────┐ │
│                                                           │ │
│                                                           │ │
│                                                           │ │
│                                                           │ │
│                                                           │ │
│                                                           │ │
│                                                           │ │
│                                                           │ │
└───────────────────────────────────────────────────────────┘ │
 ? $vga_                                      ^start  $end  *anywhere · case ignored · family, file
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Keep  [Esc] Clear  [Ctrl+F] Find                                             [Ctrl+C] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Fonts tab.*

In Settings the search matches each key and its description, so a setting is found by what it does as well as by its name. `*bright` finds `display-depth`, whose description tells displays apart "by their brightness". The foot shows the key's help and the words that matched. The sections without a match leave the left pane while the search is open, and the Changed settings section below its divider goes with them.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Settings matching *bright       │ Displays                                        1 of 12 settings
                                 │
   Displays                   1  │ Display colors and density
                                 │   display-depth      auto                    default
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
  display-depth: how many colors or shades each display can show. · “…by their brightness…”
 ? *bright_                               ^start  $end  *anywhere · case ignored · key, description
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Keep  [Esc] Clear                                                            [Ctrl+C] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Settings tab, and row 6, `display-depth  auto  default`.*

The Fonts, Effects, Looks, Settings and Help tabs search their lists on Ctrl+F, and so does every list box, such as the fonts that can fill a font set's role. In a list box's search, Enter picks the highlighted choice, as Enter in the list box does, and Esc closes the search and keeps the list box open. The Flow page offers no search of its own, so the page stays uncluttered, and Ctrl+F opens Find there.

## Find finds anything

Where nothing in front offers a search, such as the Flow page, a card or a sheet, Ctrl+F opens Find, the same row with the prompt `Find` and the same patterns. In a search row, Ctrl+F opens Find with what was typed there. Find searches every tab. It matches the settings by key and description, the fonts, font sets, looks, color schemes and effects by name, and the Flow page's parts by name and label. Its matches take the rows above the search row, each with where it lives, and the line above the prompt counts them. The person types `^term`, and Down moves the highlight from the Terminus font to the setting `term`.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 CONFIGURATION   policy open: keyboards that the rules don't identify go to the active terminal
 DISPLAYS                     DISPLAY GROUPS                             INPUTS
 ┏━━━━━━━━━━━━━━━━━━┓         ┌──────────────────────────────┐           ┌────────────────────────┐
 ┃ eDP-1            ┃━━━━━━━━▶│ console                      │◄─┬────────│ AT Translated Set 2 k… │
 ┃ by its connector ┃         │ look My-Look · VT 1          │  ┆        │ id 0001:0001           │
 ┗━━━━━━━━━━━━━━━━━━┛         └──────────────────────────────┘  ┆        └────────────────────────┘
                                                                └┄┄┄┄┄┄┄┄roaming inputs

 ┌──────────────────┐         ┌──────────────────────────────┐           ┌────────────────────────┐
 │ eDP-1            │────────►│ work                         │◄─┬────────│ AT Translated Set 2 k… │
 │ by its connector │         │ look Evening · VT 2          │  ┆        │ id 0001:0001           │
 └──────────────────┘         └──────────────────────────────┘  ┆        └────────────────────────┘
                                                                └┄┄┄┄┄┄┄┄roaming inputs

                              ┌┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┐           ┌────────────────────────┐
 ROAMING                      ┆ Active terminal              ┆◄┄┄┄┄┄┄┄┄┄┄│ All mice and touchpads │
 These input devices go to    ┆ the terminal on screen       ┆           │ mice, touchpads, trac… │
────────────────────────────────────────────────────────────────────────────────────────────────────
 ter-u16n.otb           Fonts › Bitmap › OpenType bitma… ○ not active
 term                   Settings › Session and terminal  xterm-vtium, default




 2 found in Fonts, Effects, Looks, Flow, Settings and Help
 Find ^term_                                                 ^start  $end  *anywhere · case ignored
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Go  [Esc] Close                                                              [Ctrl+C] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, and row 22, `term  Settings › Session and terminal  xterm-vtium, default`.*

Enter goes to the highlighted item, here the key `term` in Settings, as if the person had moved there. Esc closes Find and leaves the screen as it was.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Settings                        │ Session and terminal                                 10 settings
                                 │
   Fonts and text            24  │ The console's command
   Colors                    22  │   login             unset                   default
   Keyboard and mouse        18  │   oneshot           off                     default
   Key bindings              18  │ The console's terminal type
   Session and terminal      10  │   term              xterm-vtium             default
   Consoles and the VT        4  │   reset-env         on                      default
   On-screen display and no… 10  │   backspace-delete  on                      default
   Displays                  12  │ Scrollback
   Power and blanking         5  │   sb-size           1000                    default
   Images                    12  │   sb-size-cap       unset                   default
   Running vtium              5  │   sb-memory         4915200                 default
   ───────────────────────────── │ Bell
   Changed settings           0  │   bell              off                     default
                                 │ Synchronized updates
                                 │   sync-timeout      200                     default
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
  term: the value of `TERM` that programs on the console see.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Change  [?] Search  [F1] About this key  [Esc] Back, keep changes  [Ctrl+F] Find  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Settings tab, and row 9, `term  xterm-vtium  default`.*

## F1 explains what is highlighted

F1 opens help for the highlighted line in a sheet over the screen. A line that the screen cuts to fit opens in full, and so does a message that ends with `[F1]`. On a setting, F1 opens the key's whole help, as [chapter 7](07-settings.md) shows, and on a box of the Flow page it says what the box is. Where nothing more specific is highlighted, F1 lists every key of the screen. Here the person presses F1 on the Fonts tab's filter line, and the sheet lists the Fonts tab's keys. Esc closes it.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 ┌ Keys of Fonts ────────────────────────────────────────────────────────────────────────────── × ┐
 │ The Fonts tab: a line of filters, then the fonts found on this system as a tree of bitmap or   │
 │ outline, the class, the family and its styles, each font with its active mark and trust mark,  │
 │ then below a divider Active fonts, every font the configuration presents to vtium by family    │
 │ and style, each with where its activation comes from, with a preview of the highlighted font   │
 │                                                                                                │
 │   [Space]  On a family, activates every file of the family that passes the trust rule, as one  │
 │            change. Where all those files are active, deactivates them as one change. On a      │
 │            style, activates the style's file, or deactivates the file where it is active. A    │
 │            deactivation asks first when a look uses the font. On a family or a style of your   │
 │            own, asks whether to install each of its files that is not a system font yet. The   │
 │            install also activates those files, as one change. Under Active fonts, deactivates  │
 │            the style or the family in the same way, as one change, so the style or family      │
 │            leaves the list. On bitmap or outline, on a class and on Active fonts itself, does  │
 │            nothing. A whole group is too wide to activate, and the action bar does not offer   │
 │            [Space] there.                                                                      │
┌│            Let vtium use a font, color scheme, color map, shader or pointer theme.             │
││            On the command line: vtium-config activate                                          │
││            Deactivate a resource, so that vtium does not use it.                               │
││            On the command line: vtium-config deactivate                                        │
││   [A]      Activates, as one change, the fonts that the configuration uses and that are        │
││            installed and trusted but not active. Undo takes the change back, and Save makes it │
││            real. Says what it activated.                                                       │
││            Let vtium use a font, color scheme, color map, shader or pointer theme.             │
││            On the command line: vtium-config activate                                          │
└└────────────────────────────────────────────────────────────────────────────────────────────────┘
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Close  [Ctrl+F] Find                                                                [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Fonts tab.*

## The Help tab

Alt+H opens Help. The topics sit at the left, the six tabs first, and the right shows the highlighted topic. A tab's topic says what the tab shows, then lists each of its keys with what the key does, then the keys that work everywhere. A topic longer than the pane shows which of its lines are in view, and PgUp and PgDn scroll it.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Help                │ Fonts  lines 1 to 24 of 68  [PgUp] [PgDn]
                     │
  Fonts              │ The Fonts tab: a line of filters, then the fonts found on this system as a
  Effects            │ tree of bitmap or outline, the class, the family and its styles, each font
  Looks              │ with its active mark and trust mark, then below a divider Active fonts,
  Flow               │ every font the configuration presents to vtium by family and style, each
  Settings           │ with where its activation comes from, with a preview of the highlighted font
  Help               │
  Menus and Save     │   [Space]  On a family, activates every file of the family that passes the
  Mouse              │            trust rule, as one change. Where all those files are active,
  Commands           │            deactivates them as one change. On a style, activates the style's
  About              │            file, or deactivates the file where it is active. A deactivation
                     │            asks first when a look uses the font. On a family or a style of
                     │            your own, asks whether to install each of its files that is not a
                     │            system font yet. The install also activates those files, as one
                     │            change. Under Active fonts, deactivates the style or the family
                     │            in the same way, as one change, so the style or family leaves the
                     │            list. On bitmap or outline, on a class and on Active fonts
                     │            itself, does nothing. A whole group is too wide to activate, and
                     │            the action bar does not offer [Space] there.
                     │            Let vtium use a font, color scheme, color map, shader or pointer
                     │            theme.
                     │            On the command line: vtium-config activate
                     │            Deactivate a resource, so that vtium does not use it.
                     │            On the command line: vtium-config deactivate
                     │   [A]      Activates, as one change, the fonts that the configuration uses
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Ctrl+F] Search  [Ctrl+S] Save                                                [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Help tab, and row 5, `Fonts`.*

Menus and Save lists what the File and Actions menus hold. Then come the keys that work on every tab: Save, Undo and Redo, quitting, the tabs' keys, the menus, Problems, F1 and Find.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Help                │ Menus and Save  lines 1 to 24 of 45  [PgUp] [PgDn]
                     │
  Fonts              │ The File menu: New, Open, Undo, Redo, Save, Show changes, Problems, Edit as
  Effects            │ text, Revert to saved, History and Quit, with each item's letter and
  Looks              │ shortcut
  Flow               │ The Actions menu: Read devices again and Install as a system font, each
  Settings           │ greyed out with its reason where it cannot run
  Help               │
  Menus and Save     │   [?]          Opens the search row, which filters the list on this screen
  Mouse              │                as you type.
  Commands           │   [Ctrl+S]     Opens Save's review of what saving changes in
  About              │                /etc/vtium/vtium.conf. [Ctrl+S] there saves.
                     │   [Ctrl+Z]     Undoes the last change, and says what it undid. With nothing
                     │                to undo, says so.
                     │   [q]          Quits vtium-config. With changes that are not saved, it asks
                     │                first: [s] saves them and then quits, [q] quits and the draft
                     │                keeps them, and [Esc] stays. With nothing unsaved, it quits
                     │                at once.
                     │   [Tab]        Moves to the next view.
                     │   [Shift+Tab]  Moves to the view before.
                     │   [2]          Goes straight to the Effects tab.
                     │   [3]          Goes straight to the Looks tab.
                     │   [4]          Goes straight to the Flow tab.
                     │   [5]          Goes straight to the Settings tab.
                     │   [6]          Goes straight to the Help tab.
                     │   [Ctrl+C]     Quits vtium-config at once, as [q] does, and puts back the
────────────────────────────────────────────────────────────────────────────────────────────────────
 [?] Search  [Ctrl+S] Save  [Ctrl+F] Find                                      [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Help tab, and row 11, `Menus and Save`.*

Mouse says what a click does, and how to select text to copy while vtium-config has the mouse.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Help                │ Mouse
                     │
  Fonts              │   Click on a menu's name
  Effects            │     Opens that menu.
  Looks              │   Click on a tab's name
  Flow               │     Goes to that tab.
  Settings           │   Click on a row of a list
  Help               │     Highlights the row. A click on the highlighted row opens it, as [Enter]
  Menus and Save     │     does.
  Mouse              │   Click on a button of the action bar
  Commands           │     Does what the button's key does.
  About              │   Click on the top row's counts
                     │     A click on the problems count opens the Problems screen, and a click on
                     │     the count not saved opens Show changes.
                     │   Click on a menu item
                     │     Chooses the item.
                     │   Click outside the menu
                     │     Closes the menu.
                     │   Click on a choice
                     │     Picks the choice. A click on the choice already picked keeps it, as
                     │     [Enter] does.
                     │
                     │ To select text to copy while vtium-config has the mouse, hold [Shift] and
                     │ drag.
                     │
                     │
────────────────────────────────────────────────────────────────────────────────────────────────────
 [?] Search  [Ctrl+S] Save  [Ctrl+F] Find                                      [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Help tab, and row 12, `Mouse`.*

Commands lists the commands, which work from a shell in a terminal of any size, each with its options and one line on what it does. Among them are the options that play a macro, which [chapter 11](11-macros.md) uses.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Help                │ Commands  lines 1 to 24 of 105  [PgUp] [PgDn]
                     │
  Fonts              │ Each command works from a shell, in a terminal of any size, as vtium-config
  Effects            │ COMMAND.
  Looks              │
  Flow               │   flow [--json]             show how the draft connects displays and input
  Settings           │                             devices
  Help               │   diff                      show how the draft differs from the installed
  Menus and Save     │                             vtium.conf
  Mouse              │   install [--force] [--overwrite]
  Commands           │                             check the draft and install it as
  About              │                             /etc/vtium/vtium.conf
                     │   get KEY                   show a setting's value in the draft
                     │   set KEY VALUE             change a setting in the draft
                     │   set --unset KEY           put a setting back to its default
                     │   revert [--dry-run]        throw away the draft's changes
                     │   new [--dry-run]           start the draft over from the defaults
                     │   rule add [--before N] 'KIND MATCH -> TARGET'
                     │                             add a rule
                     │   rule set N 'KIND MATCH -> TARGET'
                     │                             replace rule N
                     │   rule set N [--selector S] [--target T]
                     │                             change what rule N matches or where it sends
                     │   rule move N --before M | --last
                     │                             move rule N
                     │   rule rm N                 remove rule N
────────────────────────────────────────────────────────────────────────────────────────────────────
 [?] Search  [Ctrl+S] Save  [Ctrl+F] Find                                      [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Help tab, and row 13, `Commands`.*

About shows vtium-config's name and version, and what it sets up.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Help                │ About
                     │
  Fonts              │ vtium-config 0.1.0-alpha.12
  Effects            │ vtium-config sets up the vtium console: its fonts, font sets, settings and
  Looks              │ display groups. vtium-config checks each change before it saves the change.
  Flow               │
  Settings           │
  Help               │
  Menus and Save     │
  Mouse              │
  Commands           │
  About              │
                     │
                     │
                     │
                     │
                     │
                     │
                     │
                     │
                     │
                     │
                     │
                     │
                     │
                     │
────────────────────────────────────────────────────────────────────────────────────────────────────
 [?] Search  [Ctrl+S] Save  [Ctrl+F] Find                                      [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Help tab, and row 14, `About`.*

Help answers Ctrl+F too. The search matches each topic's lines, and the left pane keeps the topics that match, each with how many of its lines match. The right pane shows the matching lines of the highlighted topic.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Help                │ Fonts  7 lines match  lines 1 to 23 of 48  [PgUp] [PgDn]
                     │
  Fonts            7 │ The Fonts tab: a line of filters, then the fonts found on this system as a
  Effects          2 │ tree of bitmap or outline, the class, the family and its styles, each font
  Looks            4 │ with its active mark and trust mark, then below a divider Active fonts,
  Commands         3 │ every font the configuration presents to vtium by family and style, each
                     │ with where its activation comes from, with a preview of the highlighted font
                     │   [Space]  On a family, activates every file of the family that passes the
                     │            trust rule, as one change. Where all those files are active,
                     │            deactivates them as one change. On a style, activates the style's
                     │            file, or deactivates the file where it is active. A deactivation
                     │            asks first when a look uses the font. On a family or a style of
                     │            your own, asks whether to install each of its files that is not a
                     │            system font yet. The install also activates those files, as one
                     │            change. Under Active fonts, deactivates the style or the family
                     │            in the same way, as one change, so the style or family leaves the
                     │            list. On bitmap or outline, on a class and on Active fonts
                     │            itself, does nothing. A whole group is too wide to activate, and
                     │            the action bar does not offer [Space] there.
                     │            Let vtium use a font, color scheme, color map, shader or pointer
                     │            theme.
                     │            On the command line: vtium-config activate
                     │            Deactivate a resource, so that vtium does not use it.
                     │            On the command line: vtium-config deactivate
                     │   [A]      Activates, as one change, the fonts that the configuration uses
 ? *activ_                                           ^start  $end  *anywhere · case ignored · topic
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Keep  [Esc] Clear  [Ctrl+F] Find                                             [Ctrl+C] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Help tab, and row 5, `Fonts  7`.*

Where it leaves you: nothing has changed since the save of 2026-11-28 11:30: `padnoir · 4 problems`. History lists four versions.
