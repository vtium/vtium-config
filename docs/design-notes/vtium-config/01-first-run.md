# Opening vtium-config on a first run

Where this chapter starts: vtium runs on padnoir, a laptop with one built-in display, eDP-1, and its own keyboard. `/etc/vtium/vtium.conf` was installed on 2026-11-12 at 08:53. It holds one look, My-Look, which draws the font set cullet-mono at 10 pt in the vga color scheme, and one terminal, console, which uses My-Look on every VT. Its rules send eDP-1 and the keyboard to console and let the pointers roam. The person who uses padnoir has never run vtium-config.

## The configuration vtium-config makes

The person types `vtium config tui` at the console. vtium-config keeps no configuration of the person's yet, so it makes one. It copies `/etc/vtium/vtium.conf` with every line and comment, and names the copy padnoir, after the machine. Nothing on the screen marks this step. The copy is the draft, a file under `~/.config/vtium/drafts/` that keeps the person's work across a quit, and the draft has no step of its own. [ADR-1403](https://github.com/vtium/vtium/blob/main/docs/architecture/platform/ADR-1403-vtium-conf-holds-the-configuration-as-one-flow-from-the-displays-to-the-input-devices-and-vtium-config-draws-it.md) D8 says where the draft comes from, and D11 why the screens never show it.

The configuration is the one open document, as a file is in a word processor. Every change edits it, ● marks it while it holds changes that are not saved, and one Save writes it to `/etc/vtium/vtium.conf`.

## The frame

vtium-config opens on the Flow tab. Every screen has the same three regions: the top row, the viewer under it, and the action bar along the bottom.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 3 problems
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
 ╔═════════════════╗  ┌──────────────────────────┐  ┌─────────────┐
 ║ Add display     ║  │ eDP-1                    │  │ HDMI-A-1    │
 ║ Choose… [Enter] ║  │ in display group console │  │ in no route │
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Space] Pick  [Enter] Open  [a] Add route  [Ctrl+S] Save  [.] More            [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab.*

The top row holds the File and Actions menus, each marked ▾, then a bar and the six tabs. At its right are the open configuration's facts: its name, padnoir, and the count of problems that `vtium check-config` finds. No ● follows the name, because padnoir is still the installed file's text. Each count opens what it counts, so a click on "3 problems", or Alt+P, opens the Problems screen. The three problems were already in the installed file.

The viewer shows the open tab. On the Flow tab it draws the configuration as paths. The display eDP-1 sends its picture to the terminal console, and the keyboard AT Translated Set 2 types into it. The mice and touchpads roam: they type into the active terminal, whichever one is on screen. A line says that one keyboard and one display are in no path yet, the ThinkPad Extra Buttons and HDMI-A-1. NEW PATH below builds a path, and PARTS lists the displays and inputs the machine has. [Chapter 6](06-flow.md) wires them.

The bottom row is the action bar. Each button names its key in brackets and then its action, as `[Enter] Open`, and a click on the button does what the key does. `[F10] Menu` and `[q] Quit` sit at its right. Where the row has no room for every action, its last button is `[.] More`, which opens the rest as a small menu. So no action is out of reach of the bar.

## The problems

Alt+P, or Problems in the File menu, opens the Problems screen over the whole viewer. Each problem says in one sentence what is wrong, and the key that fixes it sits at the end of its line. None of the three stops Save, so each is a warning.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Problems
 3 warnings, and Save still works.

 Warnings
   A font that the configuration uses is not active.                          [f] Activate the font
   You cannot activate NotoColorEmoji.ttf. The font fails the trust rule.        [f] Go to the font
   Font set cullet-mono needs the font Symbols Nerd Font Mono, and no font    [f] Edit the font set
   of that name is installed. To install a font that a font set needs, see
   https://vtium.github.io/vtium/fonts/#install-a-missing-font.

















────────────────────────────────────────────────────────────────────────────────────────────────────
 [F1] Help  [Esc] Close  [Ctrl+F] Find  [Ctrl+S] Save                                      [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the first problem, row 7, `A font that the configuration uses is not active.`*

All three are about the fonts that My-Look's font set names. Terminus, in `ter-u16n.otb`, is installed and trusted but not active, and the first problem says so. Noto Color Emoji fails the trust rule, and Symbols Nerd Font Mono is not installed at all. `f`, Enter or a click on a problem plays its fix, and the key's label says what the fix does: `[f] Activate the font`, `[f] Go to the font` or `[f] Edit the font set`. F1 opens the rest of the highlighted problem, such as where it is and the package that installs a missing font. A fix goes to the place where the problem can be mended and, where it can, makes the change on the open document. It never saves, so Undo takes the change back. The person only looks today, and Esc closes the screen. [Chapter 10](10-problems-and-fonts.md) fixes them.

## The tabs

The letters drawn bold and underlined in the top row open the menus and tabs with Alt. Alt+F opens File, Alt+A Actions, Alt+N Fonts, Alt+E Effects, Alt+L Looks, Alt+O Flow, Alt+S Settings and Alt+H Help. The digits 1 to 6 go to the tabs as well, and Tab steps through them. The person looks at each tab once.

Alt+N opens Fonts. Enter on Organize by cycles through Family, Writing system, Family → Writing system and Writing system → Family. Each group opens in the list. A family can belong to several groups. For example, Cullet Mono appears under both Outline and Monospaced. All families lists each family once.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Organize by: Family                    5 families · 2 active │ [Enter] By writing system
 ○ not all active · Activate needed fonts (1)                 │ [Ctrl+F] Search all families
 ▸ Bitmap (1)                                                 │
 ▸ Outline (4)                                                │
 ▸ Monospaced (3)                                             │
 ▸ Proportional (2)                                           │
 ▸ Nerd Fonts (1)                                             │
 ▸ Powerline (1)                                              │
 ▸ Color emoji (1)                                            │
 ▸ Box drawing (3)                                            │
 ▸ File types                                                 │
 ▸ All families (5)                                           │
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
 [Ctrl+F] Search  [Enter] By writing system  [Ctrl+S] Save  [.] More           [F10] Menu  [q] Quit
```

*Marks: The Fonts tab and Organize by on row 3 are highlighted. The top row underlines the letters F, A, n, E, L, o, S and H in bold.*

The pane at the right describes the highlighted row. Activate needed fonts would activate the one installed font that padnoir needs and can use. Enter on a family opens its card with a sample, its styles, its state and the looks that use it.

On a family, `[h]` moves the row to Hidden fonts at the bottom of the list. Hiding a family leaves its activation unchanged. End reaches the group and Enter opens it. Enter on a hidden family returns it to its usual place. [Chapter 2](02-font-and-size.md) opens the tree by file type.

Alt+E opens Effects. Its groups are the vtlooks (look files that choose filters), the color maps, the shaders and the filters. Each filter's row says which drawing paths draw it. The color filters draw on both the CPU path and the GPU path. The spatial filters come from the shader files, and the GPU path draws them all, while the CPU path draws only the package's scanlines and mask. vtium ships five shaders, and padnoir has all five active. [Chapter 5](05-looks-and-effects.md) goes through them.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 3 problems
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
  warm.cube  ○ not active       │ │                                                               │
  loose.cube not active · trust │ │                                                               │
  mine.cube  your own           │ │                                                               │
 Shaders                        │ │                                                               │
  curvature.v… ● active         │ │                                                               │
  glow.vtshad… ● active         │ │                                                               │
  mask.vtshad… ● active         │ │                                                               │
  scanlines.v… ● active         │ │                                                               │
  sharpen.vts… ● active         │ │                                                               │
 Filters                        │ │                                                               │
  gamma       color: CPU+GPU    │ │                                                               │
  contrast    color: CPU+GPU    │ │                                                               │
  tint        color: CPU+GPU    │ └───────────────────────────────────────────────────────────────┘
  color-blind color: CPU+GPU    │ This terminal cannot display images, so effects cannot be
  cube        color: CPU+GPU    │ previewed here.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Open  [Ctrl+F] Search  [Ctrl+S] Save  [F1] Help                       [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Effects tab, row 3, `Show: All ▾`.*

Alt+L opens Looks. Its list holds the looks first, each with a line under its name that gives its size and font. My-Look, which this console draws, is on top and marked `this console`, and its line reads `10 pt Cullet Mono`. vtium's three built-in looks follow: default, vt-console and builtin, which load with the vtium binary alone. They cannot be removed or renamed, and `[c] Copy` makes a look of the person's own from one. The section `▾ Font sets and pointer themes` starts open below the looks. It lists the font sets, color schemes, and pointer themes. The highlighted look's card sits beside the list, above a preview. Its Fonts line says that one of My-Look's fonts is missing and two are not active: the three that the Problems screen named.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Looks                            │ My-Look
   My-Look  this console · 1 fon… │ Used by        console
     10 pt Cullet Mono            │ Font set       cullet-mono
   default               built in │ Text font      Cullet Mono
     automatic size, cullet-mono… │ Size           10 pt
   vt-console            built in │ Color scheme   vga
     automatic size, terminus, b… │ Effects        No filter
   builtin               built in │ Fonts          ○ 1 font missing, 2 not active
     automatic size, vtium-built… │                [Enter] says which and why
 ▾ Font sets and pointer themes   │
 Font sets                        │ ┌ 1/4 Shell · Current VT font [s] Next ───────────────────────┐
   broken                         │ │user@desk:~/notes$ ls -l                                     │
   cullet-mono     1 font missing │ │drwxr-xr-x  2 user user 4096 Nov 10 09:12 drafts             │
   latin1                         │ │-rw-r--r--  1 user user 1823 Nov 10 09:14 plan.txt           │
   minspec-16                     │ │-rwxr-xr-x  1 user user  512 Nov  9 17:40 build.sh           │
   proof                          │ │user@desk:~/notes$ colors                                    │
   tiny5                          │ │red green yellow magenta cyan white                          │
 Color schemes                    │ │grey red green yellow magenta cyan white                     │
   legacy                         │ │Bold text and italic text beside plain text.                 │
   vga                            │ │┌──────────┬──────────┐                                      │
   nord                           │ ││ name     │ size     │                                      │
   solarized                      │ │├──────────┼──────────┤                                      │
   solarized-black                │ ││ plan.txt │ 1.8 KiB  │                                      │
   solarized-white                │ │└──────────┴──────────┘                                      │
   soft-black                     │ └─────────────────────────────────────────────────────────────┘
   base16-dark                    │ Pictures need a terminal with kitty graphics.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Open  [n] New look  [r] Remove  [c] Copy  [Ctrl+S] Save  [.] More     [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 4, `My-Look  this console · 1 fon…`.*

Alt+S opens Settings, with the sections at the left and the keys of the highlighted section at the right. Each key shows its value, and whether the configuration changes it from vtium's default. The installed file sets its font in My-Look, not at the top of the file, so `font-name` reads unset here. Below a divider, Changed settings lists each key whose value differs from the configuration as vtium-config last loaded it. Nothing has changed yet, so it counts 0. The foot of the viewer describes the highlighted section in one line.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Settings                            │ Fonts and text · 24 settings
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
  The console's font and its size, who draws box-drawing and block characters, how blinking text
  looks, and which way text runs.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Open  [Ctrl+F] Search  [Ctrl+S] Save  [F1] Help                       [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Settings tab, row 5, `Fonts and text  24`.*

Alt+H opens Help, which [chapter 8](08-finding-things.md) reads with the other ways of finding things.

## The menus

F10 or Alt+F opens File, which holds what a person does with the configuration as a document. Each item has a letter of its own, drawn bold and underlined, which picks the item while the menu is open, and its shortcut sits in the right-hand column. An item that cannot act is greyed out, with its reason after a dot. Nothing has changed yet, so Undo, Redo, Show changes and Revert to saved have nothing to act on. Save… opens Save's review even so. History lists the versions that a save replaced, and no save has replaced one yet.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 3 problems
┌───────────────────────────────────┐───────────────────────────────────────────────────────────────
│ New…                              │
│ Open                            › │
├───────────────────────────────────┤
│ Undo · nothing to undo   Ctrl+Z   │
│ Redo · nothing to redo   Ctrl+Y   │
├───────────────────────────────────┤
│ Save…                    Ctrl+S   │
│ Show changes · none               │
│ Problems                  Alt+P   │
│ Edit as text…                     │
├───────────────────────────────────┤
│ Revert to saved… · none           │
│ History                  Ctrl+R › │
├───────────────────────────────────┤
│ Quit                          q   │
└───────────────────────────────────┘
 ║ Display         ║          ║ Display group                ║           ║ Input           ║
 ║ Choose… [Enter] ║          ║ new: display-group-1         ║           ║ Choose… [Enter] ║
 ╚═════════════════╝          ╚══════════════════════════════╝           ╚═════════════════╝

 ──────────────────────────────────────────────────────────────────────────────────────────────────
 PARTS
 DISPLAYS
 ╔═════════════════╗  ┌──────────────────────────┐  ┌─────────────┐
 ║ Add display     ║  │ eDP-1                    │  │ HDMI-A-1    │
 ║ Choose… [Enter] ║  │ in display group console │  │ in no route │
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Close  [Enter] Pick                                                     [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. In the menu, bold and underlined, N of New…, O of Open, S of Save…, P of Problems, E of Edit as text…, H of History, Q of Quit. Highlighted: the File menu, row 3, `New…`.*

Alt+A opens Actions. Read devices again acts at once, outside the document. It never waits for Save, and it never counts as a change. Install as a system font asks first, and its answer is a change to the document, which Save makes real. A look reaches the console through Use, `u` in the Looks tab, which [chapter 2](02-font-and-size.md) shows. Install as a system font is greyed out here, because the highlighted row is no font of the person's own.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 3 problems
────────┌───────────────────────────────────────────────────────┐───────────────────────────────────
        │ Read devices again                                    │
        │ Install as a system font… · on a font of your own     │
        └───────────────────────────────────────────────────────┘
 ▸ Outline (4)                                                │
 ▸ Monospaced (3)                                             │
 ▸ Proportional (2)                                           │
 ▸ Nerd Fonts (1)                                             │
 ▸ Powerline (1)                                              │
 ▸ Color emoji (1)                                            │
 ▸ Box drawing (3)                                            │
 ▸ File types                                                 │
 ▸ All families (5)                                           │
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
 [Esc] Close  [Enter] Pick                                                     [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. In the menu, bold and underlined, R of Read devices again. Highlighted: the Actions menu.*

Esc closes the menu, and the Fonts tab is open again.

## Sizes

vtium-config is designed for a terminal of 100×30, the size of most screens in this book. It runs at 80×25 too. There each screen is shorter, the top row's facts get shorter, and the action bar moves more of its actions under `[.] More`. On Looks at 80×25, `.` opens a menu of the rest, from Remove and Copy to Help.

```text
 File ▾  Actions ▾ │ Fonts Effects Looks Flow Settings Help padnoir · 3 problems
────────────────────────────────────────────────────────────────────────────────
 Looks                          │ My-Look
   My-Look  this console · 1 f… │ Used by        console
     10 pt Cullet Mono          │ Font set       cullet-mono
   default             built in │ Text font      Cullet Mono
     automatic size, cullet-mo… │ Size           10 pt
   vt-console          built in │ Color scheme   vga
     automatic size, terminus,… │ Effects        No filter
   builtin             built in │ Fonts          ○ 1 font missing, 2 not active
     automatic size, vtium-bui… │                [Enter] says which and why
 ▾ Font sets and pointer themes │
 Font sets                      │ ┌ 1/4 Shell · Current VT font [s] Next ─────┐
                                    ┌──────────────────────────────────────────┐
                                    │ Remove                               r   │
                                    │ Copy                                 c   │
                                    │ Rename                              F2   │
                                    │ Search                          Ctrl+F   │
                                    │ Use                                  u   │
                                    │ Picture | sample                     p   │
                                    │ Test card                            s   │
                                    │ Text area size set by programs       w   │
                                    │ Help                                F1   │
────────────────────────────────────└──────────────────────────────────────────┘
 [Enter] Open  [n] New look  [Ctrl+S] Save  [.] More       [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 4, `My-Look  this console · 1 f…`. Drawn at 80×25.*

Below 80×25 no frame fits. The screen says what it needs in one line, and `q` quits. The commands, such as `vtium-config set` and `vtium-config fonts`, work in a terminal of any size. A machine whose own console is smaller can still be configured over ssh, from a larger terminal.

```text
vtium-config needs 80×25. This screen is 79×24. [q] Quit























```

*Marks: none. Drawn at 79×24, the size of a terminal too small for the frame.*

Where it leaves you: padnoir is open on the Fonts tab, a copy of the installed file with no change: `padnoir · 3 problems`. My-Look draws cullet-mono at 10 pt, and History is empty.
