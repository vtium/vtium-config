# Opening vtium-config on a first run

Where this chapter starts: vtium runs on padnoir, a laptop with one built-in display, eDP-1, and its own keyboard. `/etc/vtium/vtium.conf` was installed on 2026-11-12 at 08:53. It holds one look, My-Look, which draws the font set cullet-mono at 10 pt in the vga color scheme, and one terminal, console, which uses My-Look on every VT. Its rules send eDP-1 and the keyboard to console and let the pointers roam. The person who uses padnoir has never run vtium-config.

## The configuration vtium-config makes

The person types `vtium config tui` at the console. vtium-config keeps no configuration of the person's yet, so it makes one. It copies `/etc/vtium/vtium.conf` with every line and comment, and names the copy padnoir, after the machine. Nothing on the screen marks this step. The copy is the draft, a file under `~/.config/vtium/drafts/` that keeps the person's work across a quit, and the draft has no step of its own. [ADR-1403](../../architecture/platform/ADR-1403-vtium-conf-holds-the-configuration-as-one-flow-from-the-displays-to-the-input-devices-and-vtium-config-draws-it.md) D8 says where the draft comes from, and D11 why the screens never show it.

The configuration is the one open document, as a file is in a word processor. Every change edits it, ● marks it while it holds changes that are not saved, and one Save writes it to `/etc/vtium/vtium.conf`.

## The frame

vtium-config opens on the Flow tab. Every screen has the same three regions: the top row, the viewer under it, and the action bar along the bottom.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 CONFIGURATION   policy open: keyboards that the rules don't identify go to the active terminal
 DISPLAYS                     DISPLAY GROUPS                             INPUTS
 ┏━━━━━━━━━━━━━━━━━━┓         ┌──────────────────────────────┐           ┌────────────────────────┐
 ┃ eDP-1            ┃━━━━━━━━▶│ console                      │◄─┬────────│ AT Translated Set 2 k… │
 ┃ by its connector ┃         │ look My-Look · every VT      │  ┆        │ id 0001:0001           │
 ┗━━━━━━━━━━━━━━━━━━┛         └──────────────────────────────┘  ┆        └────────────────────────┘
                                                                └┄┄┄┄┄┄┄┄roaming inputs

                              ┌┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┐           ┌────────────────────────┐
 ROAMING                      ┆ Active terminal              ┆◄┄┄┄┄┄┄┄┄┄┄│ All mice and touchpads │
 These input devices go to    ┆ the terminal on screen       ┆           │ mice, touchpads, trac… │
 the active terminal.         └┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┘           └────────────────────────┘
 1 keyboard and 1 display are in no route yet.
 ──────────────────────────────────────────────────────────────────────────────────────────────────
 NEW ROUTE    Pick an input device and a display. Press [a] to add the route.
 ╔═════════════════╗          ╔══════════════════════════════╗           ╔═════════════════╗
 ║ Display         ║          ║ Display group                ║           ║ Input           ║
 ║ Choose… [Enter] ║          ║ new: display-group-1         ║           ║ Choose… [Enter] ║
 ╚═════════════════╝          ╚══════════════════════════════╝           ╚═════════════════╝

 ──────────────────────────────────────────────────────────────────────────────────────────────────
 PARTS
 DISPLAYS
 ╔══════════════════════╗  ┌──────────────────────────┐  ┌─────────────┐
 ║ Display              ║  │ eDP-1                    │  │ HDMI-A-1    │
 ║ Add display… [Enter] ║  │ in display group console │  │ in no route │
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Space] Pick  [Enter] Open  [a] Add route  [Ctrl+S] Save  [.] More            [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab.*

The top row holds the File and Actions menus, each marked ▾, then a bar and the six tabs. At its right are the open configuration's facts: its name, padnoir, and the count of problems that `vtium check-config` finds. No ● follows the name, because padnoir is still the installed file's text. Each count opens what it counts, so a click on "4 problems", or Alt+P, opens the Problems screen. The four problems were already in the installed file.

The viewer shows the open tab. On the Flow tab it draws the configuration as paths. The display eDP-1 sends its picture to the terminal console, and the keyboard AT Translated Set 2 types into it. The mice and touchpads roam: they type into the active terminal, whichever one is on screen. A line says that one keyboard and one display are in no path yet, the ThinkPad Extra Buttons and HDMI-A-1. NEW PATH below builds a path, and PARTS lists the displays and inputs the machine has. [Chapter 6](06-flow.md) wires them.

The bottom row is the action bar. Each button names its key in brackets and then its action, as `[Enter] Open`, and a click on the button does what the key does. `[F10] Menu` and `[q] Quit` sit at its right. Where the row has no room for every action, its last button is `[.] More`, which opens the rest as a small menu. So no action is out of reach of the bar.

## The problems

Alt+P, or Problems in the File menu, opens the Problems screen over the whole viewer. Each problem names where it is, then says in full what is wrong and what to do. None of the four stops Save, so each is a warning.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Problems
 4 warnings, and Save still works. [f] fixes the highlighted problem.

 Warnings
   Fonts                                                                                    [f] Fix
     1 font that the configuration uses is not active
     To fix the problem, activate the font. [f] runs Activate needed fonts.
   Fonts                                                                                    [f] Fix
     You cannot activate NotoColorEmoji.ttf. The font fails the trust rule.
     /usr/local/share/fonts/NotoColorEmoji.ttf: the file belongs to user 1000, and only root may own
     it. To fix the problem, give the file and each folder above it to root. Remove write access for
     all other users.
   cullet-mono.vtfrit line 1                                                                [f] Fix
     The font /usr/share/fonts/misc/ter-u16n.otb is not active. vtium treats the font as missing and
     draws its characters from the next font in the font set. A font is active while
     /etc/vtium/batch.conf lists the path of the font file. To activate the font, press [Space] on
     it in vtium-config's Fonts tab, or run vtium-config activate with the path of the file. Then
     install the change.
   vtium.conf                                                                               [f] Fix
     Font set cullet-mono needs the font Symbols Nerd Font Mono, and no font of that name is
     installed. To install a font that a font set needs, see
     https://vtium.github.io/vtium/fonts/#install-a-missing-font.
     To resolve the problem, make the font files available on this machine. Install the package
     ttf-nerd-fonts-symbols-mono.

 Problems that stop Save come first, then warnings. Each group follows the order of the tabs.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [f] Fix  [F1] Help  [Esc] Close  [Ctrl+F] Find                                            [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the first problem's three lines, `Fonts` and `1 font that the configuration uses is not active`.*

All four are about the fonts that My-Look's font set names. Terminus, in `ter-u16n.otb`, is installed and trusted but not active. Two problems name it: the first, which counts the fonts that can be activated as they stand, and the font set file's own. Noto Color Emoji fails the trust rule, and Symbols Nerd Font Mono is not installed at all. `[f] Fix` on a problem plays its fix. A fix goes to the place where the problem can be mended and, where it can, makes the change on the open document. It never saves, so Undo takes the change back. The person only looks today, and Esc closes the screen. [Chapter 10](10-problems-and-fonts.md) fixes them.

## The tabs

The letters drawn bold and underlined in the top row open the menus and tabs with Alt. Alt+F opens File, Alt+A Actions, Alt+N Fonts, Alt+E Effects, Alt+L Looks, Alt+O Flow, Alt+S Settings and Alt+H Help. The digits 1 to 6 go to the tabs as well, and Tab steps through them. The person looks at each tab once.

Alt+N opens Fonts. The fonts the machine has form a tree. Its first level splits them into bitmap and outline fonts, and each of those opens into classes, such as Monospace or Symbols and glyphs. A class opens into families, and a family into its styles, each one a file. Bitmap and Outline are open at first, and every class is closed, so even a machine with a thousand fonts first shows a short list. Each row counts its fonts and how many are active.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Show: All fonts ▾                         6 fonts · 3 active │ 5 fonts found
 ○ not all active · Activate needed fonts (1)                 │
 ▾ Bitmap                         2 fonts · 1 active          │ A filter other than All fonts
   ▸ OpenType bitmaps             1 font · 0 active           │ leaves out each font the font
   ▸ Built into vtium             1 font · 1 active           │ helper has not described.
 ▾ Outline                        4 fonts · 2 active          │
   ▸ Monospace                    2 fonts · 2 active          │ [Enter] lists the filters
   ▸ Sans serif                   1 font · 0 active           │
   ▸ Symbols and glyphs           1 font · 0 active           │
 ▾ Not installed                  named by a font set         │
   Symbols Nerd Font Mono         ✗ missing · My-Look         │
  ─────────────────────────────────────────────────────────── │
 ▸ Active fonts                   3 fonts                     │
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
────────────────────────────────────────────────────────────────────────────────────────────────────
 [A] Activate needed (1)  [Ctrl+F] Search  [Ctrl+S] Save  [.] More             [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Fonts tab, row 3, `Show: All fonts ▾`.*

The filter line at the top is highlighted, and the pane at the right describes the highlighted row. The second row belongs to the configuration itself: padnoir uses one font that is installed and trusted but not active, and `[A]` activates it. Under the tree, Not installed lists a font that a font set names but no file was found for. The sample characters box draws the highlighted font. [Chapter 2](02-font-and-size.md) opens the tree.

Alt+E opens Effects. Its groups are the vtlooks (look files that choose filters), the color maps, the shaders and the filters. Each filter's row says which drawing paths draw it. The color filters draw on both the CPU path and the GPU path. The spatial filters come from the shader files, and the GPU path draws them all, while the CPU path draws only the package's scanlines and mask. vtium ships five shaders, and padnoir has all five active. [Chapter 5](05-looks-and-effects.md) goes through them.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Show: All ▾         1–20 of 27 │ ┌ the sample screen, with no filter ────────────────────────────┐
                                │ │                                                               │
 vtlooks                        │ │                                                               │
  No filter  built in           │ │                                                               │
  amber      preset             │ │                                                               │
  crt        preset             │ │                                                               │
  green      preset, hidden     │ │                                                               │
  green      admin's, error     │ │                                                               │
  sepia      admin's            │ │                                                               │
 Color maps                     │ │                                                               │
  sepia.cube ● active           │ │                                                               │
  warm.cube  ○ not active       │ └───────────────────────────────────────────────────────────────┘
  loose.cube not active · trust │ vtium-config cannot show effects here, because this terminal sho…
  mine.cube  your own           │
 Shaders                        │
  curvature.v… ● active         │
  glow.vtshad… ● active         │
  mask.vtshad… ● active         │
  scanlines.v… ● active         │
  sharpen.vts… ● active         │
 Filters                        │
  gamma       color: CPU+GPU    │
  contrast    color: CPU+GPU    │
  tint        color: CPU+GPU    │
  color-blind color: CPU+GPU    │
  cube        color: CPU+GPU    │
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Open  [Ctrl+F] Search  [Ctrl+S] Save  [F1] Help                       [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Effects tab, row 3, `Show: All ▾`.*

Alt+L opens Looks. Its one list holds the looks, the font sets, the color schemes and the pointer themes, and the highlighted look's card sits beside the list, above a preview. The list starts with vtium's three built-in looks, default, vt-console and builtin, which load with the vtium binary alone. They cannot be removed or renamed, and `[c] Copy` makes a look of the person's own from one. My-Look's row says that one of its fonts is missing and two are not active: the three that the Problems screen named. The card's `Smallest cell` is the look's `min-cell`, which My-Look leaves at any.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Looks                            │ My-Look                The display group console uses this look
   default · built in             │
   vt-console · built in          │ Font set       cullet-mono
   builtin · built in             │ Size           10 pt
   My-Look · 1 font missing, 2 n… │ Color scheme   vga
 Font sets                        │ vtlook         No filter
   broken                         │ Pointer theme  vtium's own pictures, from vtium.conf
   cullet-mono · 1 font missing   │ Smallest cell  any
   latin1                         │ Fonts          ○ 1 font missing, 2 not active
   minspec-16                     │                [Enter] says which and why
   proof                          │ ┌ drawn in the console's current font ────────────────────────┐
   tiny5                          │ │user@desk:~/notes$ ls -l                                     │
 Color schemes                    │ │drwxr-xr-x  2 user user 4096 Nov 10 09:12 drafts             │
   legacy                         │ │-rw-r--r--  1 user user 1823 Nov 10 09:14 plan.txt           │
   vga                            │ │-rwxr-xr-x  1 user user  512 Nov  9 17:40 build.sh           │
   nord                           │ │user@desk:~/notes$ colors                                    │
   solarized                      │ │red green yellow magenta cyan white                          │
   solarized-black                │ │grey red green yellow magenta cyan white                     │
   solarized-white                │ │Bold text and italic text beside plain text.                 │
   soft-black                     │ │┌──────────┬──────────┐                                      │
   base16-dark                    │ ││ name     │ size     │                                      │
   base16-light                   │ │├──────────┼──────────┤                                      │
   paper                          │ ││ plan.txt │ 1.8 KiB  │                                      │
   dusk                           │ │└──────────┴──────────┘                                      │
   loose                          │ └─────────────────────────────────────────────────────────────┘
   broken                         │ Pictures need a terminal with kitty graphics.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Open  [n] New  [r] Remove  [c] Copy  [Ctrl+S] Save  [.] More          [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 7, `My-Look · 1 font missing, 2 n…`.*

Alt+S opens Settings, with the sections at the left and the keys of the highlighted section at the right. Each key shows its value, and whether the configuration changes it from vtium's default. The installed file sets its font in My-Look, not at the top of the file, so `font-name` reads unset here. Below a divider, Changed settings lists each key whose value differs from the configuration as vtium-config last loaded it. Nothing has changed yet, so it counts 0. The foot of the viewer describes the highlighted section in one line.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Settings                            │ Fonts and text                                   24 settings
                                     │
   Fonts and text                24  │ Font
   Colors                        22  │   font-name              unset                   default
   Keyboard and mouse            18  │   font-frits             /etc/vtium/fonts        default
   Key bindings                  18  │   font-paths             unset                   default
   Session and terminal          10  │   font-engine            unset                   default
   Consoles and the VT            4  │   font-ligatures         on                      default
   On-screen display and notices 10  │ Font size and spacing
   Displays                      17  │   font-size              0                       default
   Power and blanking             5  │   font-hinting           unset                   default
   Images                        12  │   font-line-spacing      unset                   default
   Running vtium                  5  │ Box drawing and block characters
   ───────────────────────────────── │   glyph-source           unset                   default
   Changed settings               0  │   glyph-source-box       unset                   default
                                     │   glyph-source-block     unset                   default
                                     │   glyph-source-braille   unset                   default
                                     │   glyph-source-sextants  unset                   default
                                     │   glyph-source-octants   unset                   default
                                     │   glyph-source-legacy    unset                   default
                                     │ Missing characters
                                     │   missing                box                     default
                                     │ Blinking
                                     │   blink                  on                      default
                                     │   blink-text             partial                 default
  The console's font and its size, who draws box-drawing and block characters, how blinking text l…
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Open  [Ctrl+F] Search  [Ctrl+S] Save  [F1] Help                       [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Settings tab, row 5, `Fonts and text  24`.*

Alt+H opens Help, which [chapter 8](08-finding-things.md) reads with the other ways of finding things.

## The menus

F10 or Alt+F opens File, which holds what a person does with the configuration as a document. Each item has a letter of its own, drawn bold and underlined, which picks the item while the menu is open, and its shortcut sits in the right-hand column. An item that cannot act is greyed out, with its reason after a dot. Nothing has changed yet, so Undo, Redo, Save, Show changes and Revert to saved have nothing to act on. History lists the versions that a save replaced, and no save has replaced one yet.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
┌──────────────────────────────────────────────┐────────────────────────────────────────────────────
│ New…                                         │ rules don't identify go to the active terminal
│ Open                                       › │                         INPUTS
├──────────────────────────────────────────────┤─────────────┐           ┌────────────────────────┐
│ Undo · nothing to undo              Ctrl+Z   │             │◄─┬────────│ AT Translated Set 2 k… │
│ Redo · nothing to redo              Ctrl+Y   │very VT      │  ┆        │ id 0001:0001           │
├──────────────────────────────────────────────┤─────────────┘  ┆        └────────────────────────┘
│ Save… · nothing to save             Ctrl+S   │                └┄┄┄┄┄┄┄┄roaming inputs
│ Show changes · none                          │
│ Problems                             Alt+P   │┄┄┄┄┄┄┄┄┄┄┄┄┄┐           ┌────────────────────────┐
│ Edit as text…                                │             ┆◄┄┄┄┄┄┄┄┄┄┄│ All mice and touchpads │
├──────────────────────────────────────────────┤screen       ┆           │ mice, touchpads, trac… │
│ Revert to saved… · nothing to drop           │┄┄┄┄┄┄┄┄┄┄┄┄┄┘           └────────────────────────┘
│ History                                    › │
├──────────────────────────────────────────────┤───────────────────────────────────────────────────
│ Quit                                     q   │. Press [a] to add the route.
└──────────────────────────────────────────────┘═════════════╗           ╔═════════════════╗
 ║ Display         ║          ║ Display group                ║           ║ Input           ║
 ║ Choose… [Enter] ║          ║ new: display-group-1         ║           ║ Choose… [Enter] ║
 ╚═════════════════╝          ╚══════════════════════════════╝           ╚═════════════════╝

 ──────────────────────────────────────────────────────────────────────────────────────────────────
 PARTS
 DISPLAYS
 ╔══════════════════════╗  ┌──────────────────────────┐  ┌─────────────┐
 ║ Display              ║  │ eDP-1                    │  │ HDMI-A-1    │
 ║ Add display… [Enter] ║  │ in display group console │  │ in no route │
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Close  [Enter] Pick                                                     [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. In the menu, bold and underlined, N of New…, O of Open, P of Problems, E of Edit as text…, H of History, Q of Quit. Highlighted: the File menu, row 3, `New…`.*

Alt+A opens Actions. Read devices again acts at once, outside the document. It never waits for Save, and it never counts as a change. Install as a system font asks first, and its answer is a change to the document, which Save makes real. A look reaches the console through Use, `u` in the Looks tab, which [chapter 2](02-font-and-size.md) shows. Install as a system font is greyed out here, because the highlighted row is no font of the person's own.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────┌───────────────────────────────────────────────────────┐───────────────────────────────────
 Show: A│ Read devices again                                    │ fonts found
 ○ not a│ Install as a system font… · on a font of your own     │
 ▾ Bitma└───────────────────────────────────────────────────────┘ filter other than All fonts
   ▸ OpenType bitmaps             1 font · 0 active           │ leaves out each font the font
   ▸ Built into vtium             1 font · 1 active           │ helper has not described.
 ▾ Outline                        4 fonts · 2 active          │
   ▸ Monospace                    2 fonts · 2 active          │ [Enter] lists the filters
   ▸ Sans serif                   1 font · 0 active           │
   ▸ Symbols and glyphs           1 font · 0 active           │
 ▾ Not installed                  named by a font set         │
   Symbols Nerd Font Mono         ✗ missing · My-Look         │
  ─────────────────────────────────────────────────────────── │
 ▸ Active fonts                   3 fonts                     │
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
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Close  [Enter] Pick                                                     [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. In the menu, bold and underlined, R of Read devices again. Highlighted: the Actions menu.*

Esc closes the menu, and the Fonts tab is open again.

## Sizes

vtium-config is designed for a terminal of 100×30, the size of most screens in this book. It runs at 80×25 too. There each screen is shorter, the top row's facts get shorter, and the action bar moves more of its actions under `[.] More`. On Looks at 80×25, `.` opens a menu of the rest, from Remove and Copy to Help.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help      4 problems
────────────────────────────────────────────────────────────────────────────────
 Looks                    │ My-Look    The display group console uses this look
   default · built in     │
   vt-console · built in  │ Font set       cullet-mono
   builtin · built in     │ Size           10 pt
   My-Look · 1 font miss… │ Color scheme   vga
 Font sets                │ vtlook         No filter
   broken                 │ Pointer theme  vtium's own pictures, from vtium.co…
   cullet-mono · 1 font … │ Smallest cell  any
   latin1                 │ Fonts          ○ 1 font missing, 2 not active
   minspec-16             │                [Enter] says which and why
   proof                  │ ┌ drawn in the console's current font ────────────┐
   tiny5                  │ │user@desk:~/notes$ ls -l                         │
 Color schemes            │ │drwxr-xr-x  2 user user 4096 Nov 10 09:12 drafts │
   legacy                 │ │-rw-r--┌──────────────────────────────────────────┐
   vga                    │ │-rwxr-x│ Remove                               r   │
   nord                   │ │user@de│ Copy                                 c   │
   solarized              │ │red gre│ Search                          Ctrl+F   │
   solarized-black        │ │grey re│ Use                                  u   │
   solarized-white        │ │Bold te│ Picture | sample                     p   │
   soft-black             │ └───────│ Text area size set by programs       w   │
   base16-dark            │ Pictures│ Help                                F1   │
────────────────────────────────────└──────────────────────────────────────────┘
 [Enter] Open  [n] New  [Ctrl+S] Save  [.] More            [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 7, `My-Look · 1 font miss…`. Drawn at 80×25.*

Below 80×25 no frame fits. The screen says what it needs in one line, and `q` quits. The commands, such as `vtium-config set` and `vtium-config fonts`, work in a terminal of any size. A machine whose own console is smaller can still be configured over ssh, from a larger terminal.

```text
vtium-config needs 80×25. This screen is 79×24. [q] Quit























```

*Marks: none. Drawn at 79×24, the size of a terminal too small for the frame.*

Where it leaves you: padnoir is open on the Fonts tab, a copy of the installed file with no change: `padnoir · 4 problems`. My-Look draws cullet-mono at 10 pt, and History is empty.
