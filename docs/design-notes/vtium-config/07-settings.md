# Settings

The save at 11:30 on 2026-11-28 puts two display groups on eDP-1. The console group uses My-Look on VT 1, and work uses Evening on VT 2. The top row reads `padnoir · 3 problems`. History lists four snapshots.

Settings lists the top-level keys of vtium.conf. These keys apply across the console. A look or a display group can override some of them. Both `/etc/vtium/vtium.conf.example` and `vtium --help` describe the keys.

## A section's keys

Alt+S opens Settings. As the person moves between sections on the left, the keys on the right change with the selection. The last section, Changed settings, counts keys whose values differ from the file vtium-config loaded. The count starts at zero.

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

Enter moves into the list of keys. The person moves down to `glyph-source` and presses Enter to open the list of choices. End highlights `auto`, which uses the font wherever it has a glyph and vtium's own shapes elsewhere. The choice above it, `none`, shows the missing character marker throughout the group. A group's own key, such as `glyph-source-box`, takes precedence.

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
                                                              ┌───────────────────┐
                                                              │ ● unset (default) │
                                                              │ ○ font            │
                                                              │ ○ sprites         │
                                                              │ ○ none            │
                                                              │ ○ auto            │
                                                              └───────────────────┘
                                     │   missing                box                     default
                                     │ Blinking
                                     │   blink                  on                      default
                                     │   blink-text             partial                 default
  glyph-source: how to draw six character groups, including box drawing and blocks.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Pick  [Esc] Back  [Ctrl+F] Search  [F1] Help  [Ctrl+S] Save                       [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Settings tab, row 16, `glyph-source  unset  default`, and row 22, `○ auto`.*

Enter keeps the selection as one change. The key now reads `changed`, and Changed settings counts one.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 3 problems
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
   ───────────────────────────────── │   glyph-source           auto                    changed
   Changed settings               1  │   glyph-source-box       unset                   default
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
  glyph-source: how to draw six character groups, including box drawing and blocks.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Change  [Ctrl+F] Search  [F1] About this key  [Ctrl+S] Save  [.] More             [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Settings tab, row 16, `glyph-source  auto  changed`.*

Home moves to `font-name`. Enter opens a text field on the same line. An empty value uses the default. The person types `ter`.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Settings                            │ Fonts and text · 24 settings
                                     │
   Fonts and text                24  │ Font
   Colors                        22  │   font-name              ter_
   Keyboard and mouse            18  │   font-frits             /etc/vtium/fonts        default
   Key bindings                  18  │   font-paths             unset                   default
   Session and terminal          10  │   font-engine            unset                   default
   Consoles and the VT            4  │   font-ligatures         on                      default
   On-screen display and notices 10  │ Font size and spacing
   Displays                      17  │   font-size              0                       default
   Power and blanking             5  │   font-hinting           unset                   default
   Images                        12  │   font-line-spacing      unset                   default
   Running vtium                  5  │ Box drawing and block characters
   ───────────────────────────────── │   glyph-source           auto                    changed
   Changed settings               1  │   glyph-source-box       unset                   default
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
  Type the value, then press [Enter]. An empty value uses the default.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Cancel  [Enter] Keep  [Backspace] Delete                                       [Ctrl+C] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Settings tab, row 6, `font-name  ter_`.*

Esc cancels the edit. F1 opens the full help for `font-name`, including its default and current value.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 ┌ Settings ─────────────────────────────────────────────────────────────────────────────────── × ┐
 │ Settings › Fonts and text › font-name                                                          │
 │                                                                                                │
 │ The console's font.                                                                            │
 │                                                                                                │
 │ The value is the name of a font set, a file `NAME.vtfrit` in `/etc/vtium/fonts`, or of a kbd   │
 │ console font. The value can also be the absolute path of a PSF, BDF or TrueType font file,     │
 │ which vtium then uses alone.                                                                   │
 │                                                                                                │
 │ When unset, the built-in look `default` decides. If vtium cannot use the font, vtium draws     │
 │ Terminus, else its built-in font, and logs why.                                                │
 │                                                                                                │
 │ `default` draws Cullet Mono where the character cell is at least 8x16 pixels, else bitmap      │
 │ Terminus, else vtium's built-in font. Behind those fonts, `default` adds icons, emoji and GNU  │
 │ Unifont. If the font that this key names does not exist, vtium also falls back to Terminus.    │
 │ vtium does the same when the font's cell is smaller than the look's `min-cell`. The font set's │
 │ own layers, then Unifont, stand behind Terminus. A look's own `font-name` wins over this key.  │
 │ The built-in looks `vt-console` and `builtin` also win, because they name their own fonts. The │
 │ built-in looks are in the vtium program itself, and read no font set file.                     │
 │                                                                                                │
 │ vtium does not read the console font that vconsole.conf names. To use that font, name that     │
 │ font here. The minspec build, the smallest build, tries Terminus first, then Cullet Mono.      │
 │                                                                                                │
 │   Default    unset                                                                             │
 │   Now        unset, default                                                                    │
 └────────────────────────────────────────────────────────────────────────────────────────────────┘
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Close  [Ctrl+Z] Undo  [Ctrl+F] Find  [Ctrl+S] Save                                  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Settings tab.*

Esc closes the help. When a top-level key has a problem, the row shows `problem` and the message below explains why. None of padnoir's three problems concerns a top-level key.

## Changed settings

Esc returns to the sections. End highlights Changed settings. The list groups the keys by section and shows each old value beside its new one.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Settings                            │ Changed settings · 1 setting
                                     │
   Fonts and text                24  │ Fonts and text
   Colors                        22  │   glyph-source  unset                → auto
   Keyboard and mouse            18  │
   Key bindings                  18  │
   Session and terminal          10  │
   Consoles and the VT            4  │
   On-screen display and notices 10  │
   Displays                      17  │
   Power and blanking             5  │
   Images                        12  │
   Running vtium                  5  │
   ───────────────────────────────── │
   Changed settings               1  │
                                     │
                                     │
                                     │
                                     │
                                     │
                                     │
                                     │
                                     │
                                     │
  This list shows each setting whose value changed since vtium-config loaded the configuration.
  Each row gives the section, the old value and the new value.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Open  [Ctrl+F] Search  [Ctrl+S] Save  [Ctrl+Z] Undo  [F1] Help        [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Settings tab, row 17, `Changed settings  1`.*

Enter moves to `glyph-source`, and Enter again opens the list of choices. The filled circle marks the current value, `auto`.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Settings                            │ Changed settings · 1 setting
                                     │
   Fonts and text                24  │ Fonts and text
   Colors                        22  │   glyph-source  unset                → auto
                                                     ┌───────────────────┐
                                                     │ ○ unset (default) │
                                                     │ ○ font            │
                                                     │ ○ sprites         │
                                                     │ ○ none            │
                                                     │ ● auto            │
                                                     └───────────────────┘
   Images                        12  │
   Running vtium                  5  │
   ───────────────────────────────── │
   Changed settings               1  │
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
  glyph-source: how to draw six character groups, including box drawing and blocks.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Pick  [Esc] Back  [Ctrl+F] Search  [Ctrl+Z] Undo  [F1] Help  [Ctrl+S] Save        [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Settings tab, row 6, `glyph-source  unset  → auto`, and row 12, `● auto`.*

Home highlights `unset (default)`, and Enter restores the original value. That removes the line for `glyph-source` from the draft. Changed settings is empty again, and the top row loses its ●.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Settings                            │ Changed settings · 0 settings
                                     │
   Fonts and text                24  │ No setting has changed since vtium-config loaded the
   Colors                        22  │ configuration.
   Keyboard and mouse            18  │
   Key bindings                  18  │
   Session and terminal          10  │
   Consoles and the VT            4  │
   On-screen display and notices 10  │
   Displays                      17  │
   Power and blanking             5  │
   Images                        12  │
   Running vtium                  5  │
   ───────────────────────────────── │
   Changed settings               0  │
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
 [Enter] Change  [Ctrl+F] Search  [F1] About this key  [Ctrl+S] Save  [.] More             [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Settings tab.*

## Edit as text

File › Edit as text… opens a copy of the configuration in the person's editor. As with `vtium config edit`, vtium-config tries `$VISUAL`, then `$EDITOR`, then vi. The person changes `font-size = 12` to `font-size = 13` under `[look My-Look]`.

When the editor exits, vtium-config runs `vtium check-config` on the copy and keeps the edit as one change. If the check finds problems, vtium-config asks whether to save anyway. The person can press `e` to edit again. Ctrl+Z undoes the last edit.

The Looks tab shows the new size. Changed settings stays empty because this size belongs to My-Look. The book's laptop has no editor, so the next screen starts with the edited text already in the draft.

## Revert to saved

The person prefers 12 pt after all. File › Revert to saved… asks before dropping every change since the last save. Changing the size added one line and removed one.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Settings                            │ Changed settings · 0 settings
                                     │
   Fonts and text                24  │ No setting has changed since vtium-config loaded the
   Colors                        22  │ configuration.
   Keyboard and mouse            18  │
   Key bindings                  18  │
   Session and terminal          10  │
   Consoles and the VT            4  │
   On-screen display and notices 10  │
   Displays                      17  │
   Power and blanking             5  │
   Images                        12  │
   Running vtium                  5  │
   ───────────────────────────────── │
   Changed settings               0  │
                                     │
                                     │
                                     │
                                     │
                                     │
                                     │
                                     │
┌ Not saved ───────────────────────────────────────────────────────────────────────────────────────┐
│ The look My-Look uses Cullet Mono at 13 pt.                                                      │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
 Drop every change since the last save? You lose 1 change: 1 line added, 1 removed.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [y] Yes  [Esc] Cancel
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Settings tab and row 17, `Changed settings  0`.*

The person presses `y`, and the top row loses its ●. The message reads “Reverted to the saved file, /etc/vtium/vtium.conf. [Ctrl+Z] brings back the change.”

My-Look uses 12 pt again. The configuration matches the 11:30 save, and History still lists four snapshots.
