# Finding things

The configuration on padnoir still matches the 11:30 save on 2026-11-28. My-Look uses 12 pt, and the top row reads `padnoir · 3 problems`.

Ctrl+F searches the current list. A second Ctrl+F opens Find across all tabs. F1 explains the highlighted item, and the Help tab lists the keys. See [ADR-1403](https://github.com/vtium/vtium/blob/main/docs/architecture/platform/ADR-1403-vtium-conf-holds-the-configuration-as-one-flow-from-the-displays-to-the-input-devices-and-vtium-config-draws-it.md) D11.

## Ctrl+F searches a list

Ctrl+F or `?` opens a search row above the action bar. The prompt on the left shows the pattern. The hint on the right names the fields that the list searches. Patterns ignore case. For example, `^mono` matches the start of a name and `$vga` matches its end. Both `*mono` and `mono` match anywhere in the name.

On the Fonts tab, Ctrl+F searches family and file names across the groups. Typing `*mono` gives a short list with two families, Cullet Mono and DejaVu Sans Mono. The right pane shows which look uses the highlighted family.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Organize by: Family · matching *mono         2 of 5 families │ Cullet Mono
 ○ not all active · Activate needed fonts (1)                 │
   Cullet Mono                                active          │ styles   Regular
   DejaVu Sans Mono                           active          │ state    active
                                                              │ used by  My-Look
                                                              │
                                                              │ Available in Looks
                                                              │ [Enter] Open font card
                                                              │ [h] Hide from list
                                                              │
                                                              │ This terminal shows no pictures.
                                                              │
                                                              │
                                                              │
                                                              │
┌ Terminal  [s] Specialty ──────────────────────────────────┐ │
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

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Fonts tab and row 5, `Cullet Mono  active`.*

Enter keeps the filter and returns to the list. Esc or Backspace on an empty entry clears the filter. The person presses Esc, then Ctrl+F, and types `$vga`. No family or file name ends in `vga`.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Organize by: Family · matching $vga          0 of 5 families │ [Enter] By writing system
 ○ not all active · Activate needed fonts (1)                 │ [Ctrl+F] Search all families
 No font family or file name matches $vga.                    │
 [Backspace] edits the pattern. [Esc] clears it.              │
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
                                                              │
 ? $vga_                                      ^start  $end  *anywhere · case ignored · family, file
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Keep  [Esc] Clear  [Ctrl+F] Find                                             [Ctrl+C] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Fonts tab.*

Esc clears the search. Alt+S opens Settings, where Ctrl+F searches key names and descriptions. Typing `*bright` finds `display-depth` because its description mentions brightness. The message below the list quotes the words that match. Only sections with matches stay visible.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Settings matching *bright           │ Displays · 1 of 17 settings
                                     │
   Displays                       1  │ Display colors and density
                                     │   display-depth            auto                    default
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
 [Enter] Keep  [Esc] Clear  [Ctrl+F] Find                                             [Ctrl+C] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Settings tab, and row 6, `display-depth  auto  default`.*

In a list of choices, such as the fonts for one role in a font set, Ctrl+F filters the choices. Enter picks the highlighted choice. Esc closes the search and leaves the list open.

## Find finds anything

The person presses Esc, then Alt+O to return to Flow. Flow has no list to filter, so Ctrl+F opens Find directly. Find looks across all tabs, including the names and labels in Flow. The same patterns work here. Typing `^term` finds the file `ter-u16n.otb` and the setting `term`. Down highlights the setting.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 CONFIGURATION   policy open: keyboards that the rules don't identify go to the active terminal
 DISPLAYS                     DISPLAY GROUPS                             INPUTS
 ┏━━━━━━━━━━━━━━━━━━┓         ┌──────────────────────────────┐           ┌────────────────────────┐
 ┃ eDP-1            ┃━━━━━━━━▶│ console                      │◄─┬────────│ Laptop keys            │
 ┃ by its connector ┃         │ look My-Look · VT 1          │  ┆        │ AT Translated Set 2 k… │
 ┗━━━━━━━━━━━━━━━━━━┛         └──────────────────────────────┘  ┆        └────────────────────────┘
                                                                └┄┄┄┄┄┄┄┄roaming inputs

 ┌──────────────────┐         ┌──────────────────────────────┐           ┌────────────────────────┐
 │ eDP-1            │────────►│ work                         │◄─┬────────│ Laptop keys            │
 │ by its connector │         │ look Evening · VT 2          │  ↓ work   │ AT Translated Set 2 k… │
 ↓ 1 more route ───────────────────────────────────────────────────────────────────────────────────
 NEW ROUTE    Pick an input device and a display. Press [a] to add the route.
 ╔═════════════════╗          ╔══════════════════════════════╗           ╔═════════════════╗
 ║ Display         ║          ║ Display group                ║           ║ Input           ║
 ║ Choose… [Enter] ║          ║ new: display-group-1         ║           ║ Choose… [Enter] ║
 ╚═════════════════╝          ╚══════════════════════════════╝           ╚═════════════════╝
────────────────────────────────────────────────────────────────────────────────────────────────────
 ter-u16n.otb           Fonts › Bitmap › OpenType bitma… ○ not active
 term                   Settings › Session and terminal  xterm-vtium, default




 2 found in Fonts, Effects, Looks, Flow, Settings and Help
 Find ^term_                                                 ^start  $end  *anywhere · case ignored
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Go  [Esc] Close  [Ctrl+S] Save                                               [Ctrl+C] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, and row 22, `term  Settings › Session and terminal  xterm-vtium, default`.*

Enter opens Settings with `term` highlighted. Esc in Find would have left the person in Flow.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Settings                            │ Session and terminal · 10 settings
                                     │
   Fonts and text                24  │ The console's command
   Colors                        22  │   login             unset                   default
   Keyboard and mouse            18  │   oneshot           off                     default
   Key bindings                  18  │ The console's terminal type
   Session and terminal          10  │   term              xterm-vtium             default
   Consoles and the VT            4  │   reset-env         on                      default
   On-screen display and notices 10  │   backspace-delete  on                      default
   Displays                      17  │ Scrollback
   Power and blanking             5  │   sb-size           1000                    default
   Images                        12  │   sb-size-cap       unset                   default
   Running vtium                  5  │   sb-memory         4915200                 default
   ───────────────────────────────── │ Bell
   Changed settings               0  │   bell              off                     default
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
 [Enter] Change  [Ctrl+F] Search  [F1] About this key  [Esc] Back  [Ctrl+S] Save           [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Settings tab, and row 9, `term  xterm-vtium  default`.*

## F1 explains what is highlighted

F1 opens the full text of a short or truncated description. For a setting, the sheet shows the key's help, as in [chapter 7](07-settings.md). On a box in Flow, the sheet explains the box. Here the person presses Alt+N to return to Fonts, then F1 on Organize by. The sheet explains the four ways to group fonts and lists the keys. Esc closes the sheet.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 ┌ Keys of Fonts ────────────────────────────────────────────────────────────────────────────── × ┐
 │ Group fonts by family features, by writing system, or by both in either order. For example,    │
 │ open Bitmap and then Latin, or Latin and then Bitmap. A family appears in every group it       │
 │ matches. When Family comes first, open All families below File types to see each visible       │
 │ family once. File types lists individual files by format, class, family, and style. Active     │
 │ fonts shows what activates each file. Hidden fonts starts closed at the bottom of the list.    │
 │ The sample below the list shows the selected writing system or feature. Press [s] to switch    │
 │ samples.                                                                                       │
 │                                                                                                │
 │   [Space]  Activates the eligible files of a family together, or one style at a time. If all   │
 │            are active, deactivates them instead. A deactivation asks first when a look uses    │
 │            the font. For a user font, Save copies the files for everyone. Reversing the        │
 │            activation before Save cancels the copy. In Active fonts, deactivating a family or  │
 │            style removes it from that list. Groups and hidden families have no [Space] action. │
 │            On built-in fonts, missing fonts, or files that fail the trust rule and cannot be   │
 │            copied, [Space] explains why.                                                       │
 │            Activate a font, color scheme, color map, shader, or pointer theme.                 │
 │            On the command line: vtium-config activate                                          │
 │            Deactivate a resource, so that vtium does not use it.                               │
 │            On the command line: vtium-config deactivate                                        │
 │   [A]      Activates, as one change, the fonts that the configuration uses and that are        │
 │            installed and trusted but not active. Undo takes the change back, and Save makes it │
 │            real. Says what it activated.                                                       │
 │            Activate a font, color scheme, color map, shader, or pointer theme.                 │
 │            On the command line: vtium-config activate                                          │
 └────────────────────────────────────────────────────────────────────────────────────────────────┘
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Close  [Ctrl+F] Find  [Ctrl+S] Save                                                 [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Fonts tab.*

## The Help tab

Alt+H opens Help on the topic for the tab the person just left. The six tabs come first in the list on the left. On the right, each topic explains the tab and lists the keys available there. PgUp and PgDn scroll the text.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Help                │ Fonts  lines 1 to 24 of 71  [PgUp] [PgDn]
                     │
  Fonts              │ Group fonts by family features, by writing system, or by both in either
  Effects            │ order. For example, open Bitmap and then Latin, or Latin and then Bitmap. A
  Looks              │ family appears in every group it matches. When Family comes first, open All
  Flow               │ families below File types to see each visible family once. File types lists
  Settings           │ individual files by format, class, family, and style. Active fonts shows
  Help               │ what activates each file. Hidden fonts starts closed at the bottom of the
  Menus and Save     │ list. The sample below the list shows the selected writing system or
  Mouse              │ feature. Press [s] to switch samples.
  Commands           │
  About              │   [Space]  Activates the eligible files of a family together, or one style
                     │            at a time. If all are active, deactivates them instead. A
                     │            deactivation asks first when a look uses the font. For a user
                     │            font, Save copies the files for everyone. Reversing the
                     │            activation before Save cancels the copy. In Active fonts,
                     │            deactivating a family or style removes it from that list. Groups
                     │            and hidden families have no [Space] action. On built-in fonts,
                     │            missing fonts, or files that fail the trust rule and cannot be
                     │            copied, [Space] explains why.
                     │            Activate a font, color scheme, color map, shader, or pointer
                     │            theme.
                     │            On the command line: vtium-config activate
                     │            Deactivate a resource, so that vtium does not use it.
                     │            On the command line: vtium-config deactivate
                     │   [A]      Activates, as one change, the fonts that the configuration uses
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Ctrl+F] Search  [Ctrl+S] Save                                                [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Help tab, and row 5, `Fonts`.*

The person presses Down six times to reach Menus and Save. The topic describes the File and Actions menus and lists the keys that work across tabs.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Help                │ Menus and Save  lines 1 to 24 of 49  [PgUp] [PgDn]
                     │
  Fonts              │ The File menu: New, Open, Undo, Redo, Save, Show changes, Problems, Edit as
  Effects            │ text, Revert to saved, History and Quit, with each item's letter and
  Looks              │ shortcut
  Flow               │ The Actions menu offers Read devices again and Install as a system font.
  Settings           │ Forget sudo authorization appears while sudo is active.
  Help               │
  Menus and Save     │   [Ctrl+F] [?]  Opens the search row on this screen's list, which filters
  Mouse              │                 the list as you type. [Ctrl+F] again, in the search row,
  Commands           │                 opens Find over every tab with what you typed.
  About              │   [Ctrl+S]      Opens Save's review of what Save changes in
                     │                 /etc/vtium/vtium.conf. [Ctrl+S] there saves.
                     │                 Check the draft and install it as /etc/vtium/vtium.conf.
                     │                 On the command line: vtium-config install
                     │   [Ctrl+Z]      Undoes the last change and identifies it, or reports that
                     │                 there is nothing to undo.
                     │                 Take back the last change to the draft.
                     │                 On the command line: vtium-config undo
                     │   [q]           Quits vtium-config. With changes that are not saved, it asks
                     │                 first: [s] saves them and then quits, [q] drops them and
                     │                 quits, and [Esc] goes back. With nothing unsaved, it quits
                     │                 at once.
                     │   [Tab]         Moves to the next tab.
                     │   [Shift+Tab]   Moves to the tab before.
                     │   [2]           Opens the Effects tab.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Ctrl+F] Search  [Ctrl+S] Save                                                [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Help tab, and row 11, `Menus and Save`.*

Down highlights Mouse. This topic explains which clicks open items and how to hold Shift and drag to select text.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 3 problems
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
                     │ Hold [Shift] and drag to select text while vtium-config controls the mouse.
                     │
                     │
                     │
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Ctrl+F] Search  [Ctrl+S] Save                                                [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Help tab, and row 12, `Mouse`.*

Down again highlights Commands. Each command has a short description of what it does from a shell. [Chapter 11](11-macros.md) shows how to play a macro.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Help                │ Commands  lines 1 to 24 of 50  [PgUp] [PgDn]
                     │
  Fonts              │ Each command works from a shell, in a terminal of any size, as vtium-config
  Effects            │ COMMAND.
  Looks              │
  Flow               │ Your draft, the copy of vtium.conf that commands change:
  Settings           │   flow           show how the draft connects displays and input devices
  Help               │   diff           show how the draft differs from the installed vtium.conf
  Menus and Save     │   install        check the draft and install it as /etc/vtium/vtium.conf
  Mouse              │   get            show a setting's value in the draft
  Commands           │   set            change a setting in the draft
  About              │   revert         discard changes to the draft
                     │   new            reset the draft to the default configuration
                     │   undo           take back the last change to the draft
                     │   redo           make again the change that undo took back
                     │   edit           edit the draft in your editor
                     │   update         merge changes from the installed vtium.conf into the draft
                     │ Display groups, rules and looks:
                     │   rule           add, change, move or delete a rule
                     │   display-group  add, change or delete a display group
                     │   route          add, change, remove or try a route
                     │   label          give a display or an input device a label
                     │   look           add, change, delete or use a look
                     │ Drafts and snapshots:
                     │   draft          list, create, switch between, rename, or delete drafts
                     │   history        list snapshots of vtium.conf from previous installations
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Ctrl+F] Search  [Ctrl+S] Save                                                [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Help tab, and row 13, `Commands`.*

One more Down highlights About. The version shown here comes from the build that drew these screens.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Help                │ About
                     │
  Fonts              │ vtium-config 0.1.0-alpha.18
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
 [Ctrl+F] Search  [Ctrl+S] Save                                                [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Help tab, and row 14, `About`.*

The person presses Ctrl+F and types `*activ`. The left pane counts the matches in each topic. The right pane shows the matching entries from Fonts, including the keys for activating a family or a single style.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Help                │ Fonts  6 lines match  lines 1 to 23 of 43  [PgUp] [PgDn]
                     │
  Fonts            6 │ Group fonts by family features, by writing system, or by both in either
  Effects          2 │ order. For example, open Bitmap and then Latin, or Latin and then Bitmap. A
  Looks            4 │ family appears in every group it matches. When Family comes first, open All
  Menus and Save   1 │ families below File types to see each visible family once. File types lists
  Commands         3 │ individual files by format, class, family, and style. Active fonts shows
                     │ what activates each file. Hidden fonts starts closed at the bottom of the
                     │ list. The sample below the list shows the selected writing system or
                     │ feature. Press [s] to switch samples.
                     │   [Space]  Activates the eligible files of a family together, or one style
                     │            at a time. If all are active, deactivates them instead. A
                     │            deactivation asks first when a look uses the font. For a user
                     │            font, Save copies the files for everyone. Reversing the
                     │            activation before Save cancels the copy. In Active fonts,
                     │            deactivating a family or style removes it from that list. Groups
                     │            and hidden families have no [Space] action. On built-in fonts,
                     │            missing fonts, or files that fail the trust rule and cannot be
                     │            copied, [Space] explains why.
                     │            Activate a font, color scheme, color map, shader, or pointer
                     │            theme.
                     │            On the command line: vtium-config activate
                     │            Deactivate a resource, so that vtium does not use it.
                     │            On the command line: vtium-config deactivate
                     │   [A]      Activates, as one change, the fonts that the configuration uses
 ? *activ_                                           ^start  $end  *anywhere · case ignored · topic
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Keep  [Esc] Clear  [Ctrl+F] Find                                             [Ctrl+C] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Help tab and row 5, `Fonts  6`.*

Esc clears the filter. The configuration still matches the 11:30 save, and History lists four snapshots.
