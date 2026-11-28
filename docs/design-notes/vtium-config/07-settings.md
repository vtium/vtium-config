# Settings

Where this chapter starts: the save of 2026-11-28 at 11:30 holds two terminals on eDP-1, console on VT 1 with My-Look and work on VT 2 with Evening: `padnoir · 4 problems`. History lists four versions.

Settings holds every key of vtium.conf's top level, the ones that apply to the whole console rather than to one look or one terminal. `/etc/vtium/vtium.conf.example` and `vtium --help` describe every one.

## A section's keys

The sections sit at the left and the keys of the highlighted section at the right, so moving between sections shows their keys without Enter. Below a divider after the last section, Changed settings counts the keys whose value differs from the configuration as it was loaded. None does yet. The foot of the right pane says what the highlighted section holds.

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

Enter moves into the keys, which stand in headed groups, each with its value and whether it is changed or the default. The highlighted key's help is one line at the foot of the pane, and F1 opens all of it. A key with a fixed set of values opens them in a list box under its line, as every line with choices does. The person sets `glyph-source` to auto, so that vtium draws box and block characters itself only where the font lacks them.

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
   Changed settings           0  │   glyph-source-box     ┌───────────────────┐     default
                                 │   glyph-source-block   │ ● unset (default) │     default
                                 │   glyph-source-braille │ ○ font            │     default
                                 │   glyph-source-sextants│ ○ sprites         │     default
                                 │   glyph-source-octants │ ○ auto            │     default
                                 │   glyph-source-legacy  └───────────────────┘     default
                                 │ Missing characters
                                 │   missing                box                     default
                                 │ Blinking
                                 │   blink                  on                      default
                                 │   blink-text             partial                 default
  glyph-source: who draws box-drawing, block and similar characters (six ranges): the font, or vti…
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Pick  [Esc] Back  [F1] Help  [Ctrl+F] Find                                        [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Settings tab, row 16, `glyph-source  unset  default`, row 21, `○ auto`.*

Enter keeps the pick as one change. The key's mark now reads changed, and Changed settings counts 1.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 4 problems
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
   ───────────────────────────── │   glyph-source           auto                    changed
   Changed settings           1  │   glyph-source-box       unset                   default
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
  glyph-source: who draws box-drawing, block and similar characters (six ranges): the font, or vti…
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Change  [?] Search  [F1] About this key  [Esc] Back, keep changes  [.] More       [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Settings tab, row 16, `glyph-source  auto  changed`.*

A key whose value is typed takes the text on its own line, and an empty value means vtium's default. The person starts on `font-name`, then leaves it as it was with Esc.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Settings                        │ Fonts and text                                       24 settings
                                 │
   Fonts and text            24  │ Font
   Colors                    22  │   font-name              ter_
   Keyboard and mouse        18  │   font-frits             /etc/vtium/fonts        default
   Key bindings              18  │   font-paths             unset                   default
   Session and terminal      10  │   font-engine            unset                   default
   Consoles and the VT        4  │   font-ligatures         off                     default
   On-screen display and no… 10  │ Font size and spacing
   Displays                  12  │   font-size              0                       default
   Power and blanking         5  │   font-hinting           unset                   default
   Images                    12  │   font-line-spacing      unset                   default
   Running vtium              5  │ Box drawing and block characters
   ───────────────────────────── │   glyph-source           auto                    changed
   Changed settings           1  │   glyph-source-box       unset                   default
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
  Type the value and press [Enter]. Leave it empty to use the default.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Cancel  [Enter] Keep  [Backspace] Delete                                       [Ctrl+C] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Settings tab, row 6, `font-name  ter_`.*

F1 on a key opens its whole help, as vtium.conf's own reference gives it, with its default and its value now.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 ┌ Settings ─────────────────────────────────────────────────────────────────────────────────── × ┐
 │ Settings › Fonts and text › font-name                                                          │
 │                                                                                                │
 │ The console's font.                                                                            │
 │                                                                                                │
 │ The value is the name of a font set (a frit file, `NAME.vtfrit` in `/etc/vtium/fonts`). It can │
 │ also be the name of a kbd console font, or the absolute path of a font file, such as a PSF,    │
 │ BDF or TrueType font; vtium then uses that one font.                                           │
 │                                                                                                │
 │ When unset, vtium uses the font from vconsole.conf, or else the font set `terminus`. If vtium  │
 │ cannot find the font, it uses its built-in font and logs why.                                  │
 │                                                                                                │
 │   Default    unset                                                                             │
 │   Now        unset, default                                                                    │
 └────────────────────────────────────────────────────────────────────────────────────────────────┘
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
  font-name: the console's font.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Close  [Ctrl+Z] Undo  [Ctrl+Y] Redo  [Ctrl+F] Find                             [Ctrl+C] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Settings tab.*

Where the check finds that vtium cannot take a top-level key's value, that key's mark reads problem, the foot says the check's words, and the action bar offers `[f] Fix`. padnoir's settings have no such problem.

## Changed settings

Changed settings acts as a section does. Its keys stand under their sections' titles, each with the value it had when the configuration was loaded and its value now.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Settings                        │ Changed settings                                       1 setting
                                 │
   Fonts and text            24  │ Fonts and text
   Colors                    22  │   glyph-source  unset                  → auto
   Keyboard and mouse        18  │
   Key bindings              18  │
   Session and terminal      10  │
   Consoles and the VT        4  │
   On-screen display and no… 10  │
   Displays                  12  │
   Power and blanking         5  │
   Images                    12  │
   Running vtium              5  │
   ───────────────────────────── │
   Changed settings           1  │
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
  The settings whose values differ from the configuration as it was loaded, each with its section,…
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Open  [?] Search  [Ctrl+S] Save  [Ctrl+Z] Undo  [F1] Help  [.] More   [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Settings tab, row 17, `Changed settings  1`.*

Enter on a row opens the key's value as its own section does. The person decides that vtium's default suits them after all, and picks unset again.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Settings                        │ Changed settings                                       1 setting
                                 │
   Fonts and text            24  │ Fonts and text
   Colors                    22  │   glyph-source  unset                  → auto
   Keyboard and mouse        18  │               ┌───────────────────┐
   Key bindings              18  │               │ ○ unset (default) │
   Session and terminal      10  │               │ ○ font            │
   Consoles and the VT        4  │               │ ○ sprites         │
   On-screen display and no… 10  │               │ ● auto            │
   Displays                  12  │               └───────────────────┘
   Power and blanking         5  │
   Images                    12  │
   Running vtium              5  │
   ───────────────────────────── │
   Changed settings           1  │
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
  glyph-source: who draws box-drawing, block and similar characters (six ranges): the font, or vti…
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Pick  [Esc] Back  [Ctrl+Z] Undo  [F1] Help  [Ctrl+F] Find                         [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Settings tab, row 6, `glyph-source  unset  → auto`, row 11, `● auto`.*

A key set back to its loaded value leaves the list, and an empty list says so. The top row still counts one change, because vtium-config keeps the old value in the file as a comment, `#glyph-source=auto`. Changed settings compares values, not lines, so a comment does not count there.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Settings                        │ Changed settings                                      0 settings
                                 │
   Fonts and text            24  │ No setting has changed since the configuration was loaded.
   Colors                    22  │
   Keyboard and mouse        18  │
   Key bindings              18  │
   Session and terminal      10  │
   Consoles and the VT        4  │
   On-screen display and no… 10  │
   Displays                  12  │
   Power and blanking         5  │
   Images                    12  │
   Running vtium              5  │
   ───────────────────────────── │
   Changed settings           0  │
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
 [Enter] Change  [?] Search  [F1] About this key  [Esc] Back, keep changes  [.] More       [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Settings tab.*

## Edit as text

File › Edit as text… opens a copy of the configuration in the person's editor: `$VISUAL`, else `$EDITOR`, else vi. It is the path `vtium config edit` already takes. While the editor runs, vtium-config turns mouse reporting off, leaves its screen, and gives the terminal its own mode back. The person's editor is vim, and they change My-Look's `font-size = 12` to 13 by hand.

When the editor exits, vtium-config runs `vtium check-config` on the copy and puts the text in the configuration as one change. The message row says what the edit changed: "Edit as text: 1 line added, 1 removed, not saved. [Ctrl+Z] takes it back." Had they typed `13pt`, the check would have found a problem. The message row would then ask "The check found 1 problem: …. Edit again?", and `y` would open the editor again. The configuration keeps the text either way, since it may be unfinished, but Save refuses a configuration that fails the check. So nothing broken reaches `/etc`.

A look's `font-size` is not a top-level key, so Changed settings stays empty, and the Looks tab shows the new size. Where no editor can run, as on the machine this book's screens are drawn on, the message row says "Edit as text cannot run an editor here."

## Revert to saved

In the console's preview, 13 pt looks no better than 12 pt, and the person no longer wants either change. File › Revert to saved… drops every change since the last save. It asks first on the message row and counts what it drops: the comment and the size, two lines added and one removed.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 2 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Settings                        │ Changed settings                                      0 settings
                                 │
   Fonts and text            24  │ No setting has changed since the configuration was loaded.
   Colors                    22  │
   Keyboard and mouse        18  │
   Key bindings              18  │
   Session and terminal      10  │
   Consoles and the VT        4  │
   On-screen display and no… 10  │
   Displays                  12  │
   Power and blanking         5  │
   Images                    12  │
   Running vtium              5  │
   ───────────────────────────── │
   Changed settings           0  │
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
                                 │
  The settings whose values differ from the configuration as it was loaded, each with its section,…
 Drop every change since the last save? 2 changes are lost: 2 lines added, 1 removed.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [y] Yes  [Esc] Cancel
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Settings tab. The book's machine has no editor, so this screen was drawn with the edited text as the open configuration.*

`y` reverts, and the top row loses its ●. The message row says "Reverted to saved, as /etc/vtium/vtium.conf holds it. [Ctrl+Z] brings back the 2 changes." Revert is one step of the undo history, so Ctrl+Z straight after it brings both changes back.

Where it leaves you: padnoir is the file of 2026-11-28 11:30 again, with no change not saved: `padnoir · 4 problems`. My-Look draws at 12 pt, and History lists four versions.
