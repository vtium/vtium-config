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
 CONFIGURATION   policy open: a keyboard no rule names types into the active terminal
 DISPLAYS                     TERMINALS                                  INPUTS
 ┏━━━━━━━━━━━━━━━━━━┓         ┌──────────────────────────────┐           ┌────────────────────────┐
 ┃ eDP-1            ┃━━━━━━━━▶│ console                      │◄─┬────────│ AT Translated Set 2 k… │
 ┃ by its connector ┃         │ look My-Look · every VT      │  ┆        │ id 0001:0001           │
 ┗━━━━━━━━━━━━━━━━━━┛         └──────────────────────────────┘  ┆        └────────────────────────┘
                                                                └┄┄┄┄┄┄┄┄roaming inputs

                              ┌┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┐           ┌────────────────────────┐
 ROAMING                      ┆ Active terminal              ┆◄┄┄┄┄┄┄┄┄┄┄│ All mice and touchpads │
 These inputs type into the   ┆ the terminal on screen       ┆           │ mice, touchpads, trac… │
 active terminal.             └┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┘           └────────────────────────┘
 1 keyboard and 1 display are in no path yet.
 ──────────────────────────────────────────────────────────────────────────────────────────────────
 NEW PATH     Pick an input and a display, then [a] adds the path.
 ╔═════════════════╗          ╔══════════════════════════════╗           ╔═════════════════╗
 ║ Display         ║          ║ Terminal                     ║           ║ Input           ║
 ║ Choose… [Enter] ║          ║ new: terminal-1              ║           ║ Choose… [Enter] ║
 ╚═════════════════╝          ╚══════════════════════════════╝           ╚═════════════════╝

 ──────────────────────────────────────────────────────────────────────────────────────────────────
 PARTS
 DISPLAYS
 ╔══════════════════════╗  ┌─────────────────────────┐  ┌────────────┐
 ║ Display              ║  │ eDP-1                   │  │ HDMI-A-1   │
 ║ Add display… [Enter] ║  │ in the terminal console │  │ in no path │
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Space] Pick  [Enter] Open  [a] Add path  [Ctrl+S] Save  [.] More             [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab.*

The top row holds the File and Actions menus, each marked ▾, then a bar and the six tabs. At its right are the open configuration's facts: its name, padnoir, and the count of problems that `vtium check-config` finds. No ● follows the name, because padnoir is still the installed file's text. Each count opens what it counts, so a click on "4 problems", or Alt+P, opens the Problems list. The four problems were already in the installed file.

The viewer shows the open tab. On the Flow tab it draws the configuration as paths. The display eDP-1 sends its picture to the terminal console, and the keyboard AT Translated Set 2 types into it. The mice and touchpads roam: they type into the active terminal, whichever one is on screen. A line says that one keyboard and one display are in no path yet, the ThinkPad Extra Buttons and HDMI-A-1. NEW PATH below builds a path, and PARTS lists the displays and inputs the machine has. [Chapter 6](06-flow.md) wires them.

The bottom row is the action bar. Each button names its key in brackets and then its action, as `[Enter] Open`, and a click on the button does what the key does. `[F10] Menu` and `[q] Quit` sit at its right. Where the row has no room for every action, its last button is `[.] More`, which opens the rest as a small menu. So no action is out of reach of the bar.

## The problems

Alt+P opens the Problems list over the tab. Each line names where the problem is and what it is. None of the four stops Save, so each is a warning.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
┌ Problems ───────────────────────────────────────────────────────────────────────────────────── × ┐
│ 4 problems  each a warning: Save still works                                                     │
│  Stop Save   none                                                                                │
│  Warnings                                                                                        │
│    Fonts                      1 font the configuration uses is not active                        │
│    Fonts                      NotoColorEmoji.ttf cannot be activated: it fails the trust rule (… │
│    cullet-mono.vtfrit line 1  The font /usr/share/fonts/misc/ter-u16n.otb is not active, so vti… │
│    vtium.conf                 Font set cullet-mono needs the font Symbols Nerd Font Mono, and n… │
│ Problems that stop Save come first, then warnings, each group in tab order.                      │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
   Power and blanking         5  │   font-hinting           unset                   default
   Images                    12  │   font-line-spacing      unset                   default
   Running vtium              5  │ Box drawing and block characters
   ───────────────────────────── │   glyph-source           unset                   default
   Changed settings           0  │   glyph-source-box       unset                   default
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
 [f] Fix  [F1] Help  [Esc] Close  [Ctrl+Z] Undo  [Ctrl+Y] Redo  [Ctrl+F] Find              [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab.*

All four are about the fonts that My-Look's font set names. Terminus, in `ter-u16n.otb`, is installed and trusted but not active. Two lines name it: the first, which counts the fonts that can be activated as they stand, and the font set file's own line. Noto Color Emoji fails the trust rule, and Symbols Nerd Font Mono is not installed at all. `[f] Fix` on a line plays that problem's fix. A fix goes to the place where the problem can be mended and, where it can, makes the change on the open document. It never saves, so Undo takes the change back. The person only looks today, and Esc closes the list. [Chapter 10](10-problems-and-fonts.md) fixes them.

## The tabs

The letters drawn bold and underlined in the top row open the menus and tabs with Alt. Alt+F opens File, Alt+A Actions, Alt+N Fonts, Alt+E Effects, Alt+L Looks, Alt+O Flow, Alt+S Settings and Alt+H Help. The digits 1 to 6 go to the tabs as well, and Tab steps through them. The person looks at each tab once.

Alt+N opens Fonts. The fonts the machine has form a tree. Its first level splits them into bitmap and outline fonts, and each of those opens into classes, such as Monospace or Symbols and glyphs. A class opens into families, and a family into its styles, each one a file. Bitmap and Outline are open at first, and every class is closed, so even a machine with a thousand fonts first shows a short list. Each row counts its fonts and how many are active.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Show: All fonts ▾                         7 fonts · 4 active │ 5 fonts found
 ○ not all active · Activate missing fonts (1)                │
 ▾ Bitmap                         3 fonts · 2 active          │ A filter other than All fonts
   ▸ OpenType bitmaps             1 font · 0 active           │ leaves out each font the font
   ▸ Built into vtium             2 fonts · 2 active          │ helper has not described.
 ▾ Outline                        4 fonts · 2 active          │
   ▸ Monospace                    2 fonts · 2 active          │ [Enter] lists the filters
   ▸ Sans serif                   1 font · 0 active           │
   ▸ Symbols and glyphs           1 font · 0 active           │
 ▾ Not installed                  a font set names it         │
   Symbols Nerd Font Mono         ✗ missing · My-Look         │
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
────────────────────────────────────────────────────────────────────────────────────────────────────
 [A] Activate missing (1)  [?] Search  [Enter] Open  [Ctrl+S] Save  [.] More   [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Fonts tab, row 3, `Show: All fonts ▾`.*

The filter line at the top is highlighted, and the pane at the right describes the highlighted row. The second row belongs to the configuration itself: padnoir uses one font that is installed and trusted but not active, and `[A]` activates it. Under the tree, Not installed lists a font that a font set names but no file was found for. The sample characters box draws the highlighted font. [Chapter 2](02-font-and-size.md) opens the tree.

Alt+E opens Effects. Its groups are the vtlooks (look files that choose filters), the color maps, the shaders and the filters. The filters vtium has built are color filters, and the spatial filters such as scanlines and crt are planned: vtium reads them and does nothing with them yet. [Chapter 5](05-looks-and-effects.md) goes through them.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Show: All ▾                    │ ┌ the sample screen, with no filter ────────────────────────────┐
                                │ │                                                               │
 vtlooks                        │ │                                                               │
  No filter  built in           │ │                                                               │
  amber      preset             │ │                                                               │
  green      preset, hidden     │ │                                                               │
  green      admin's, error     │ │                                                               │
  sepia      admin's            │ │                                                               │
 Color maps                     │ │                                                               │
  sepia.cube ● active           │ │                                                               │
  warm.cube  ○ not active       │ │                                                               │
  loose.cube not active · trust │ └───────────────────────────────────────────────────────────────┘
  mine.cube  your own           │ This terminal shows no pictures, so vtium-config cannot show eff…
 Shaders  none installed        │
 Filters                        │
  gamma       color, built      │
  contrast    color, built      │
  tint        color, built      │
  color-blind color, built      │
  cube        color, built      │
  scanlines   spatial, planned  │
  sharpen     spatial, planned  │
  mask        spatial, planned  │
  curvature   spatial, planned  │
  crt         spatial, planned  │
                                │
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Space] Activate  [Enter] Open  [?] Search  [Ctrl+S] Save  [.] More           [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Effects tab, row 3, `Show: All ▾`.*

Alt+L opens Looks. Its one list holds the looks, the font sets, the color schemes and the pointer themes, and the highlighted look's card sits beside the list, above a preview. My-Look's row says that three of its fonts are not active: the three that the Problems list named.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Looks                            │ My-Look                            used by the terminal console
   My-Look · 3 fonts not active   │
 Font sets                        │ Font set       cullet-mono
   broken                         │ Size           10 pt
   cullet-mono                    │ Color scheme   vga
   latin1                         │ vtlook         No filter
   minspec-16                     │ Pointer theme  vtium's own pictures, from vtium.conf
   proof                          │ Fonts          ○ 3 fonts not active
   tiny5                          │                [Enter] says which and why
 Color schemes                    │
   legacy                         │ ┌ as the console draws it ────────────────────────────────────┐
   vga                            │ │user@desk:~/notes$ ls -l                                     │
   nord                           │ │drwxr-xr-x  2 user user 4096 Nov 10 09:12 drafts             │
   solarized                      │ │-rw-r--r--  1 user user 1823 Nov 10 09:14 plan.txt           │
   solarized-black                │ │-rwxr-xr-x  1 user user  512 Nov  9 17:40 build.sh           │
   solarized-white                │ │user@desk:~/notes$ colors                                    │
   soft-black                     │ │red green yellow magenta cyan white                          │
   base16-dark                    │ │grey red green yellow magenta cyan white                     │
   base16-light                   │ │Bold text and italic text beside plain text.                 │
   paper                          │ │┌──────────┬──────────┐                                      │
   dusk                           │ ││ name     │ size     │                                      │
   loose                          │ │├──────────┼──────────┤                                      │
   broken                         │ ││ plan.txt │ 1.8 KiB  │                                      │
 Pointer themes                   │ │└──────────┴──────────┘                                      │
   vtium's own pictures           │ └─────────────────────────────────────────────────────────────┘
   Adwaita                        │ The console draws this in its current font; a size takes effec…
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Open  [n] New  [r] Remove  [?] Search  [Ctrl+S] Save  [.] More        [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 4, `My-Look · 3 fonts not active`.*

Alt+S opens Settings, with the sections at the left and the keys of the highlighted section at the right. Each key shows its value, and whether the configuration changes it from vtium's default. The installed file sets its font in My-Look, not at the top of the file, so `font-name` reads unset here. Below a divider, Changed settings lists each key whose value differs from the configuration as vtium-config last loaded it. Nothing has changed yet, so it counts 0. The foot of the viewer describes the highlighted section in one line.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Settings                        │ Fonts and text                                       24 settings
                                 │
   Fonts and text            24  │ Font
   Colors                    22  │   font-name              unset                   default
   Keyboard and mouse        18  │   font-frits             /etc/vtium/fonts        default
   Key bindings              18  │   font-paths             unset                   default
   Session and terminal      10  │   font-engine            unset                   default
   Consoles and the VT        4  │   font-ligatures         off                     default
   On-screen display and no… 10  │ Font size and spacing
   Displays                  12  │   font-size              0                       default
   Power and blanking         5  │   font-hinting           unset                   default
   Images                    12  │   font-line-spacing      unset                   default
   Running vtium              5  │ Box drawing and block characters
   ───────────────────────────── │   glyph-source           unset                   default
   Changed settings           0  │   glyph-source-box       unset                   default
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
 [Enter] Open  [?] Search  [Ctrl+S] Save  [F1] Help  [Ctrl+F] Find             [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Settings tab, row 5, `Fonts and text  24`.*

Alt+H opens Help, which [chapter 8](08-finding-things.md) reads with the other ways of finding things.

## The menus

F10 or Alt+F opens File, which holds what a person does with the configuration as a document. Each item has a letter of its own, drawn bold and underlined, which picks the item while the menu is open, and its shortcut sits in the right-hand column. An item that cannot act is greyed out, with its reason after a dot. Nothing has changed yet, so Undo, Redo, Save, Show changes and Revert to saved have nothing to act on. History lists the versions that a save replaced, and no save has replaced one yet.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
┌──────────────────────────────────────────────┐────────────────────────────────────────────────────
│ New…                                         │ names types into the active terminal
│ Open                                       › │                         INPUTS
├──────────────────────────────────────────────┤─────────────┐           ┌────────────────────────┐
│ Undo · nothing to undo              Ctrl+Z   │             │◄─┬────────│ AT Translated Set 2 k… │
│ Redo · nothing to redo              Ctrl+Y   │very VT      │  ┆        │ id 0001:0001           │
├──────────────────────────────────────────────┤─────────────┘  ┆        └────────────────────────┘
│ Save… · nothing to save             Ctrl+S   │                └┄┄┄┄┄┄┄┄roaming inputs
│ Show changes · none                          │
│ Edit as text…                                │┄┄┄┄┄┄┄┄┄┄┄┄┄┐           ┌────────────────────────┐
├──────────────────────────────────────────────┤             ┆◄┄┄┄┄┄┄┄┄┄┄│ All mice and touchpads │
│ Revert to saved… · nothing to drop           │screen       ┆           │ mice, touchpads, trac… │
│ History                                    › │┄┄┄┄┄┄┄┄┄┄┄┄┄┘           └────────────────────────┘
├──────────────────────────────────────────────┤
│ Quit                                     q   │───────────────────────────────────────────────────
└──────────────────────────────────────────────┘[a] adds the path.
 ╔═════════════════╗          ╔══════════════════════════════╗           ╔═════════════════╗
 ║ Display         ║          ║ Terminal                     ║           ║ Input           ║
 ║ Choose… [Enter] ║          ║ new: terminal-1              ║           ║ Choose… [Enter] ║
 ╚═════════════════╝          ╚══════════════════════════════╝           ╚═════════════════╝

 ──────────────────────────────────────────────────────────────────────────────────────────────────
 PARTS
 DISPLAYS
 ╔══════════════════════╗  ┌─────────────────────────┐  ┌────────────┐
 ║ Display              ║  │ eDP-1                   │  │ HDMI-A-1   │
 ║ Add display… [Enter] ║  │ in the terminal console │  │ in no path │
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Close  [Enter] Pick                                                [F10] Menu  [Ctrl+C] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. In the menu, bold and underlined, N of New…, O of Open, E of Edit as text…, H of History, Q of Quit. Highlighted: the File menu, row 3, `New…`.*

Alt+A opens Actions, which act at once on the machine or on the console, outside the document. They never wait for Save, and they never count as a change. Try live is live, because padnoir's console is a vtium console. Install as a system font is greyed out here, because the highlighted row is no font of the person's own.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────┌────────────────────────────────────────────────────────┐──────────────────────────────────
 Show: A│ Try live                                           t   │fonts found
 ○ not a│ Read devices again                                 d   │
 ▾ Bitma│ Install as a system font… · on a font of your own      │filter other than All fonts
   ▸ Ope└────────────────────────────────────────────────────────┘aves out each font the font
   ▸ Built into vtium             2 fonts · 2 active          │ helper has not described.
 ▾ Outline                        4 fonts · 2 active          │
   ▸ Monospace                    2 fonts · 2 active          │ [Enter] lists the filters
   ▸ Sans serif                   1 font · 0 active           │
   ▸ Symbols and glyphs           1 font · 0 active           │
 ▾ Not installed                  a font set names it         │
   Symbols Nerd Font Mono         ✗ missing · My-Look         │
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
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Close  [Enter] Pick                                                     [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. In the menu, bold and underlined, T of Try live, R of Read devices again. Highlighted: the Actions menu.*

Esc closes the menu, and the Fonts tab is open again.

## Sizes

vtium-config is designed for a terminal of 100×30, the size of most screens in this book. It runs at 80×25 too. There each screen is shorter, the top row's facts get shorter, and the action bar moves more of its actions under `[.] More`. On Looks at 80×25, `.` opens a menu of the rest, from Remove and Search to Help and Find.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help      4 problems
────────────────────────────────────────────────────────────────────────────────
 Looks                    │ My-Look                used by the terminal console
   My-Look · 3 fonts not… │
 Font sets                │ Font set       cullet-mono
   broken                 │ Size           10 pt
   cullet-mono            │ Color scheme   vga
   latin1                 │ vtlook         No filter
   minspec-16             │ Pointer theme  vtium's own pictures, from vtium.con
   proof                  │ Fonts          ○ 3 fonts not active
   tiny5                  │                [Enter] says which and why
 Color schemes            │
   legacy                 │ ┌ as the console draws it ────────────────────────┐
   vga                    │ │user@desk:~/notes$ ls -l                         │
   nord                   │ │drwxr-xr-x  2 user user 4096 Nov 10 09:12 drafts │
   solarized              │ │-rw-r--r--┌────────────────────────────┐4 plan.tx│
   solarized-black        │ │-rwxr-xr-x│ Remove                 r   │0 build.s│
   solarized-white        │ │user@desk:│ Search                 ?   │         │
   soft-black             │ │red green │ Try live               t   │         │
   base16-dark            │ │grey red g│ Picture | sample       p   │         │
   base16-light           │ │Bold text │ Resize grid            w   │ext.     │
   paper                  │ └──────────│ Help                  F1   │─────────┘
   dusk                   │ The console│ Find              Ctrl+F   │t; a size…
───────────────────────────────────────└────────────────────────────┘───────────
 [Enter] Open  [n] New  [Ctrl+S] Save  [.] More            [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 4, `My-Look · 3 fonts not…`. Drawn at 80×25.*

Below 80×25 no frame fits. The screen says what it needs in one line, and `q` quits. The commands, such as `vtium-config set` and `vtium-config fonts`, work in a terminal of any size. A machine whose own console is smaller can still be configured over ssh, from a larger terminal.

```text
vtium-config needs 80×25; this screen is 79×24. [q] Quit























```

*Marks: none. Drawn at 79×24, the size of a terminal too small for the frame.*

Where it leaves you: padnoir is open on the Fonts tab, a copy of the installed file with no change: `padnoir · 4 problems`. My-Look draws cullet-mono at 10 pt, and History is empty.
