# Problems and fonts not yet active

Where this chapter starts: padnoir is the file of 2026-11-28 11:30, with two terminals: `padnoir · 4 problems`. The person keeps padnoir and travel, and travel holds one change not saved, My-Look at 14 pt. History lists four versions.

The four problems have been in the top row since [chapter 1](01-first-run.md). They are warnings, so Save has worked with them all along, but each one is something padnoir draws without. All four concern the fonts of the font set cullet-mono, which My-Look and Evening use. This chapter goes through them.

## The Problems list

Alt+P, or a click on "4 problems", opens the Problems list. Each problem is one line with where it is: the tab, or the file and its line number. Problems that stop Save come first, then the warnings, each group in the tabs' order. [ADR-1403](../../architecture/platform/ADR-1403-vtium-conf-holds-the-configuration-as-one-flow-from-the-displays-to-the-input-devices-and-vtium-config-draws-it.md) D11 sets the list.

Two of padnoir's four lines come from `vtium check-config`, the console's own check. The font ter-u16n.otb is not active, and the font set names Symbols Nerd Font Mono, which is not installed. The TUI adds two lines of its own from the fonts it finds: one font the configuration uses is not active, and NotoColorEmoji.ttf fails the trust rule. The first and third lines are the same font, Terminus, seen from two sides.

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
 │ by its connector │         │ look Evening · VT 2          │  ┆        │ id 0001:0001           │
 └──────────────────┘         └──────────────────────────────┘  ┆        └────────────────────────┘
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

────────────────────────────────────────────────────────────────────────────────────────────────────
 [f] Fix  [F1] Help  [Esc] Close  [Ctrl+Z] Undo  [Ctrl+Y] Redo  [Ctrl+F] Find              [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: row 7, `Fonts  1 font the configuration uses is not active`. On padnoir itself the check names line 2 of cullet-mono.vtfrit, the line that names ter-u16n.otb; the machine that drew this screen always writes line 1.*

A line too long for the list is cut, and F1 on it opens all of it. The last line says that the font set needs Symbols Nerd Font Mono, and where to read how to install a missing font.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
┌ Pr┌ vtium.conf ────────────────────────────────────────────────────────────────────────── × ┐─ × ┐
│ 4 │ Font set cullet-mono needs the font Symbols Nerd Font Mono, and no font of that name is │    │
│  S│ installed. To install a font that a font set needs, see                                 │    │
│  W│ https://vtium.github.io/vtium/fonts/#install-a-missing-font.                            │    │
│   └─────────────────────────────────────────────────────────────────────────────────────────┘    │
│    Fonts                      NotoColorEmoji.ttf cannot be activated: it fails the trust rule (… │
│    cullet-mono.vtfrit line 1  The font /usr/share/fonts/misc/ter-u16n.otb is not active, so vti… │
│    vtium.conf                 Font set cullet-mono needs the font Symbols Nerd Font Mono, and n… │
│ Problems that stop Save come first, then warnings, each group in tab order.                      │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
 │ by its connector │         │ look Evening · VT 2          │  ┆        │ id 0001:0001           │
 └──────────────────┘         └──────────────────────────────┘  ┆        └────────────────────────┘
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

────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Close  [Ctrl+Z] Undo  [Ctrl+Y] Redo  [Ctrl+F] Find                             [Ctrl+C] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: row 10 of the list under the sheet, `vtium.conf  Font set cullet-mono needs the font Symbols Nerd Font Mono, and n…`.*

## `[f] Fix`

Every problem offers its fix. `[f] Fix` on the action bar, Enter, or a click on the line plays the fix of the highlighted problem. [ADR-1403](../../architecture/platform/ADR-1403-vtium-conf-holds-the-configuration-as-one-flow-from-the-displays-to-the-input-devices-and-vtium-config-draws-it.md) D11 keeps one table from each kind of problem to its fix. Each fix is a short macro, a few keys and checks in the format of [chapter 11](11-macros.md), that goes to the place where the problem is solved. Where vtium-config can make the change itself, the macro makes it too. The fix for fonts that are installed but not active reads:

```text
# Fonts the configuration uses that are not active: the Fonts tab's
# Activate missing activates them as one change.
Alt+N
Expect At fonts
A
Expect "Activated"
```

*Marks: none. The macro file fonts-not-active.vtmacro, from vtium-config-core's table of fixes.*

[ADR-1208](../../architecture/font/ADR-1208-vtium-config-s-tui-plays-macros-short-scripts-of-keys-and-checks-in-a-subset-of-vhs-s-tape-format-on-a-scratch-copy-unless-a-live-run-is-asked-for-and-allowed.md) D11 says how a fix plays. vtium-config closes what is open over the tab, then plays the macro in the open session, on the open document. A fix plays no scratch copy and no live run, so the top row stays as it is. No fix presses Save, so Undo takes the change back and Save makes it real, as with any other change. A key from the terminal stops a fix the way it stops any macro.

Some problems have no fix that vtium-config can make. Their macro only goes to the place, and the message row then says what is left to do. `[f]` on the Symbols Nerd Font Mono line opens the Looks tab on the font set cullet-mono, with the search kept so the set stays in view.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Font sets                        │ Font set cullet-mono                   used by My-Look, Evening
   cullet-mono                    │
                                  │ The console reads it without errors.
                                  │
                                  │ Fonts by role
                                  │   Text          Cullet Mono                       ● active
                                  │   Text          /usr/share/fonts/misc/ter-u16n.otb○ not active
                                  │   Text          /usr/local/share/fonts/NotoColorEmoji.ttf○ not
                                  │   Text          Symbols Nerd Font Mono            ✗ missing
                                  │
                                  │ ┌ as the console draws it ────────────────────────────────────┐
                                  │ │                                                             │
                                  │ │                                                             │
                                  │ │                                                             │
                                  │ │                                                             │
                                  │ │                                                             │
                                  │ │                                                             │
                                  │ │                                                             │
                                  │ │                                                             │
                                  │ │                                                             │
                                  │ │                                                             │
                                  │ │                                                             │
                                  │ └─────────────────────────────────────────────────────────────┘
                                  │
 No automatic fix: install the font the font set names, or pick another font set.
 ? ^cullet-mono $cullet-mono                          ^start  $end  *anywhere · case ignored · name
────────────────────────────────────────────────────────────────────────────────────────────────────
 [?] Search  [Esc] Clear  [F1] Help  [Ctrl+F] Find
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, and row 4, `cullet-mono`.*

Root installs that font from a package, so the person leaves it, and Esc clears the search. `[f]` on the NotoColorEmoji.ttf line goes to the Fonts tab and says "No automatic fix: the font's owner or mode must change ([F1] on the font says how)." Root has to own the file before vtium trusts it, so the person leaves that one too.

A problem also offers its fix where it shows on its own screen: on a look's card, on a font set's detail, and on a setting's row in Settings. My-Look's card lists the font set's fonts with their marks, and its action bar offers `[f] Fix` beside `[A] Activate`.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 My-Look                                                               used by the terminal console

   Name           My-Look
   Font set       cullet-mono
   Size           12 pt
   Color scheme   vga
   vtlook         No filter
   Pointer theme  vtium's own pictures, from vtium.conf

 A size applies when vtium starts again.

 Fonts by role                                                     1 font not active · [A] Activate
   Text           Cullet Mono                                    ● active
   Text           /usr/share/fonts/misc/ter-u16n.otb             ○ not active  [A] activates it
   Text           /usr/local/share/fonts/NotoColorEmoji.ttf      ○ not active · fails trust  [Enter
   Text           Symbols Nerd Font Mono                         ✗ missing  [Enter] says why










────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Choose  [Esc] Back, keep changes  [A] Activate  [f] Fix  [t] Try live  [.] More   [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab.*

Enter on the Fonts by role line opens what the look still misses, with the reason for each font. Only Terminus is installed and trusted, and only waits to be activated.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 My-Look › What it still misses

   Text: ter-u16n.otb is installed and ○ not active. [A] activates it.
   Text: NotoColorEmoji.ttf is ○ not active: it fails trust, so vtium never activates it.
   /usr/local/share/fonts/NotoColorEmoji.ttf: the file belongs to user 1000, and only root may
   own it.
   Text: Symbols Nerd Font Mono is ✗ missing: it is not installed.

   [A] activates the 1 font that can be activated.

















────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Choose  [Esc] Back, keep changes  [A] Activate  [f] Fix  [t] Try live  [.] More   [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab.*

## Activate missing

A font draws on the console only while the batch, the file that lists the active resources, holds it. So a look whose font set names a font that is installed but not active draws without that font, and Terminus has been missing from My-Look. vtium-config lists, for the open configuration, every font that its font sets would draw and that is installed and trusted but not active. A font that a `-PATH` line or a masked list turns off on purpose does not count. [ADR-1205](../../architecture/font/ADR-1205-a-look-is-assembled-from-the-active-resources-and-a-resource-can-be-activated-only-from-a-root-owned-folder-on-a-filesystem-that-stays-mounted.md) D4 says which fonts count.

The Fonts tab's second row offers to activate them, with the count, and so does `[A] Activate missing (1)` on the action bar. The tab lists the fonts as a tree: Bitmap or Outline, then the class, then the family and its styles. Terminus sits under Bitmap › OpenType bitmaps, as one style, Regular 8×16, in the file ter-u16n.otb.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Show: All fonts ▾                         7 fonts · 4 active │ Terminus Regular
 ○ not all active · Activate missing fonts (1)                │
 ▾ Bitmap                         3 fonts · 2 active          │ file    ter-u16n.otb
   ▾ OpenType bitmaps             1 font · 0 active           │ folder  /usr/share/fonts/misc
     ▾ Terminus                   ○ not active · My-Look · Re…│ kind    bitmap, monospaced, box dr…
       Regular 8×16  ter-u16n.otb ○ not active · My-Look      │ covers  Latin, Cyrillic
   ▸ Built into vtium             2 fonts · 2 active          │ sizes   8×16
 ▾ Outline                        4 fonts · 2 active          │ state   ○ not active
   ▸ Monospace                    2 fonts · 2 active          │ trust   trusted
   ▸ Sans serif                   1 font · 0 active           │ used by My-Look, Evening
   ▸ Symbols and glyphs           1 font · 0 active           │
 ▾ Not installed                  a font set names it         │ [Space] or [A] activates it
   Symbols Nerd Font Mono         ✗ missing · My-Look         │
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
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Space] Activate  [A] Activate missing (1)  [Ctrl+S] Save  [.] More           [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Fonts tab, and row 8, `Regular 8×16  ter-u16n.otb ○ not active · My-Look`.*

The person goes back to the Problems list and presses `[f]` on its first line. The fix plays: Alt+N opens the Fonts tab, and `A` puts every such font into the configuration's batch as one change, through the same path as Space on one font. Nothing is activated on the machine until Save. The message row says what the fix did, and F1 lists the two fonts it cannot activate with their reasons.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 2 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Show: All fonts ▾                         7 fonts · 5 active │ Terminus Regular
 ○ not all active · padnoir's fonts: 1 fails trust, 1 missing │
 ▾ Bitmap                         3 fonts · 3 active          │ file    ter-u16n.otb
   ▾ OpenType bitmaps             1 font · 1 active           │ folder  /usr/share/fonts/misc
     ▾ Terminus                   ● active · My-Look · Regula…│ kind    bitmap, monospaced, box dr…
       Regular 8×16  ter-u16n.otb ● active                    │ covers  Latin, Cyrillic
   ▸ Built into vtium             2 fonts · 2 active          │ sizes   8×16
 ▾ Outline                        4 fonts · 2 active          │ state   ● active
   ▸ Monospace                    2 fonts · 2 active          │ trust   trusted
   ▸ Sans serif                   1 font · 0 active           │         changed, not saved
   ▸ Symbols and glyphs           1 font · 0 active           │ used by My-Look, Evening
 ▾ Not installed                  a font set names it         │
   Symbols Nerd Font Mono         ✗ missing · My-Look         │ This terminal shows no pictures.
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
 Activated 1 font the configuration uses. 2 more cannot be activated ([F1]).
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Space] Deactivate  [?] Search  [Enter] Open  [Ctrl+S] Save  [.] More         [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Fonts tab, and row 8, `Regular 8×16  ter-u16n.otb ● active`.*

The top row now counts two problems. The document itself activates Terminus, so both of its lines leave the list: the TUI's own line and the check's line about ter-u16n.otb. On My-Look's card, `[f] Fix` does the same through the card's own `[A]`, and on the font set's detail through Activate missing.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 2 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
┌ Problems ───────────────────────────────────────────────────────────────────────────────────── × ┐
│ 2 problems  each a warning: Save still works                                                     │
│  Stop Save   none                                                                                │
│  Warnings                                                                                        │
│    Fonts       NotoColorEmoji.ttf cannot be activated: it fails the trust rule (F1 says why)     │
│    vtium.conf  Font set cullet-mono needs the font Symbols Nerd Font Mono, and no font of that … │
│ Problems that stop Save come first, then warnings, each group in tab order.                      │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
   ▸ Monospace                    2 fonts · 2 active          │ trust   trusted
   ▸ Sans serif                   1 font · 0 active           │         changed, not saved
   ▸ Symbols and glyphs           1 font · 0 active           │ used by My-Look, Evening
 ▾ Not installed                  a font set names it         │
   Symbols Nerd Font Mono         ✗ missing · My-Look         │ This terminal shows no pictures.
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
 [f] Fix  [F1] Help  [Esc] Close  [Ctrl+Z] Undo  [Ctrl+Y] Redo  [Ctrl+F] Find              [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: row 7, `Fonts  NotoColorEmoji.ttf cannot be activated: it fails the trust rule (F1 says why)`.*

A fix is a change like any other, so Ctrl+Z takes it back. The message row names what Undo took back, and Ctrl+Y puts it back again.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Show: All fonts ▾                         7 fonts · 4 active │ Terminus Regular
 ○ not all active · Activate missing fonts (1)                │
 ▾ Bitmap                         3 fonts · 2 active          │ file    ter-u16n.otb
   ▾ OpenType bitmaps             1 font · 0 active           │ folder  /usr/share/fonts/misc
     ▾ Terminus                   ○ not active · My-Look · Re…│ kind    bitmap, monospaced, box dr…
       Regular 8×16  ter-u16n.otb ○ not active · My-Look      │ covers  Latin, Cyrillic
   ▸ Built into vtium             2 fonts · 2 active          │ sizes   8×16
 ▾ Outline                        4 fonts · 2 active          │ state   ○ not active
   ▸ Monospace                    2 fonts · 2 active          │ trust   trusted
   ▸ Sans serif                   1 font · 0 active           │ used by My-Look, Evening
   ▸ Symbols and glyphs           1 font · 0 active           │
 ▾ Not installed                  a font set names it         │ [Space] or [A] activates it
   Symbols Nerd Font Mono         ✗ missing · My-Look         │
                                                              │ This terminal shows no pictures.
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
 Undid Activate missing, 1 font. [Ctrl+Y] redoes it.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Space] Activate  [A] Activate missing (1)  [Ctrl+S] Save  [.] More           [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Fonts tab, and row 8, `Regular 8×16  ter-u16n.otb ○ not active · My-Look`.*

The person presses Ctrl+Y, and Terminus is active in the document again.

### When the check refuses the file

Warnings never stop a save, but an error makes `vtium check-config` refuse the file. Had the person also typed `palette = solarised` in Settings, the check would refuse it. Save's review would then list the error first, with its place and its line, under "1 problem to fix". Under the error, the review says what the person can do. They can fix it: Esc goes back, and Alt+P there lists the problems. They can stop and come back later, because the draft already keeps every change. Or they can save anyway, and the review says what that means for the console. Ctrl+S on the review then asks "Save anyway, with 1 problem? vtium may fall back to its defaults." on the message row, and a yes saves the file as it is. `[f] Fix` on a setting's problem goes to the key in Settings and says what to do there.

```text


┌ Save to /etc/vtium/vtium.conf ──────────────────────────────────────────────────────────────── × ┐
│  1 change · fonts unchanged                                                                      │
│                                                                                                  │
│  @@ [look big]                                                                                   │
│      3  [look big]                                                                               │
│      4  font-name = proof                                                                        │
│      5 +font-size = 11                                                                           │
│                                                                                                  │
│  1 problem to fix: vtium check-config refuses the file as it is.                                 │
│    Flow  line 9: palette = solarised needs a built-in palette                                    │
│  To fix it: [Esc] goes back, and [Alt+P] there lists the problems.                               │
│  To come back later, stop here: your changes are kept and open next time.                        │
│  To save anyway, press [Ctrl+S] again, and vtium-config asks first.                              │
│    If vtium cannot use the file, it may fall back to its defaults.                               │
│    The consoles running now keep their configuration until vtium restarts,                       │
│    and you can decline the restart that vtium-config offers after saving.                        │
│    History keeps the file this replaces, and Use this version puts it back.                      │
│  1 warning: you can save with it, or fix it first.                                               │
│    Flow  1 keyboard and 2 pointers are in no path                                                │
│                                                                                                  │
│  vtium reads vtium.conf when it starts.                                                          │
│  After saving, vtium-config offers to restart vtium where it runs.                               │
│  sudo asks for your password once.                                                               │
│                                                                                                  │
│                                                                                                  │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘


```

*Marks: Bold: the title `Save to /etc/vtium/vtium.conf` and `1 change · fonts unchanged`. This screen is drawn from the screen goldens (the snapshot save-stopped of vtium-config-tui), on the screen goldens' machine, whose one change sets the look big to 11 pt. The snapshot draws Save's sheet alone, without the frame around it.*

## Saving the font

The person presses Ctrl+S. Save's review says that vtium.conf is unchanged and lists ter-u16n.otb among the fonts it activates. It lists the two warnings that stay.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 2 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
┌ Save to /etc/vtium/vtium.conf ──────────────────────────────────────────────────────────────── × ┐
│  1 change · 1 change to the active fonts                                                         │
│                                                                                                  │
│  vtium.conf is unchanged.                                                                        │
│  Fonts it activates or deactivates                                                               │
│         +/usr/share/fonts/misc/ter-u16n.otb                                                      │
│                                                                                                  │
│  2 warnings: you can save with them, or fix them first.                                          │
│    vtium.conf  Font set cullet-mono needs the font Symbols Nerd Font Mono, and no font of that … │
│    Fonts       NotoColorEmoji.ttf cannot be activated: it fails the trust rule (F1 says why)     │
│  [Esc] goes back, and [Alt+P] there lists the problems to fix.                                   │
│                                                                                                  │
│  Each terminal uses the change at its next login. sudo asks for your password once.              │
│                                                                                                  │
│                                                                                                  │
│                                                                                                  │
│                                                                                                  │
│                                                                                                  │
│                                                                                                  │
│                                                                                                  │
│                                                                                                  │
│                                                                                                  │
│                                                                                                  │
│                                                                                                  │
│                                                                                                  │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Ctrl+S] Save  [w] Whole file  [Esc] Cancel  [F1] Help  [Ctrl+F] Find                     [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Fonts tab.*

Ctrl+S on the review saves, and sudo asks for the password once. The message row says "Saved /etc/vtium/vtium.conf: 1 change.", and Terminus draws in My-Look from the next login.

After the save, vtium-config reads the batch again, because the save activated a font. So the Fonts tab shows Terminus as active, and the top row counts `padnoir · 2 problems`.

Where it leaves you: the save of 2026-11-28 at 12:10 activates Terminus. Noto Color Emoji and Symbols Nerd Font Mono stay missing, so vtium-config counts `padnoir · 2 problems`. History lists five versions, the newest the file that the save of 12:10 replaced.
