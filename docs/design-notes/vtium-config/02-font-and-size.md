# Choosing a font and its size

Where this chapter starts: padnoir is open on the Fonts tab, the same as the installed file: `padnoir · 4 problems`. My-Look draws cullet-mono at 10 pt, and History is empty.

The person finds 10 pt small on padnoir's display and wants Cullet Mono one size larger. Before changing the size, they look at the fonts the machine has.

## Looking through the fonts

The Fonts tab lists the fonts as a tree, which [chapter 1](01-first-run.md) introduced: bitmap or outline, then the class, then the family, then its styles. Enter or Right opens a node, and Left or Esc closes it again. The pane at the right describes the highlighted row without Enter.

Space activates fonts or deactivates them, but only a family or a single style. The person highlights the Monospace class and presses Space, and the message line says why nothing happens. A class can hold hundreds of fonts, and a font set never needs every one of them.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Show: All fonts ▾                         7 fonts · 4 active │ Monospace
 ○ not all active · Activate missing fonts (1)                │
 ▾ Bitmap                         3 fonts · 2 active          │ kind    Outline
   ▸ OpenType bitmaps             1 font · 0 active           │ fonts   2 fonts · 2 active
   ▸ Built into vtium             2 fonts · 2 active          │ has     2 families
 ▾ Outline                        4 fonts · 2 active          │
   ▸ Monospace                    2 fonts · 2 active          │ [Space] activates a family or one
   ▸ Sans serif                   1 font · 0 active           │ style, not a whole group, so a font
   ▸ Symbols and glyphs           1 font · 0 active           │ set never takes in every font of a
 ▾ Not installed                  a font set names it         │ kind. [Enter] opens the group.
   Symbols Nerd Font Mono         ✗ missing · My-Look         │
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
 [Space] activates a family or one style, not a whole group. Open it first.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [A] Activate missing (1)  [?] Search  [Enter] Open  [Ctrl+S] Save  [.] More   [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Fonts tab, row 9, `▸ Monospace  2 fonts · 2 active`.*

Right opens Monospace, and Right again moves to its first family, Cullet Mono. The family's row shows its mark, the look that uses it and its styles. Cullet Mono is vtium's own font, active and used by My-Look. The pane says what Space would do here: deactivate the family's one file. Space on a family acts on every file of it that passes the trust rule. So a font set draws the family's real Bold and Italic instead of making them up. The person wants to keep Cullet Mono, so they leave it as it is.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Show: All fonts ▾                         7 fonts · 4 active │ Cullet Mono
 ○ not all active · Activate missing fonts (1)                │
 ▾ Bitmap                         3 fonts · 2 active          │ kind    Outline
   ▸ OpenType bitmaps             1 font · 0 active           │ class   Monospace
   ▸ Built into vtium             2 fonts · 2 active          │ styles  Regular
 ▾ Outline                        4 fonts · 2 active          │ files   1 file
   ▾ Monospace                    2 fonts · 2 active          │ state   ● active
     ▸ Cullet Mono                ● active · My-Look · Regula…│ trust   trusted
     ▸ DejaVu Sans Mono           ● active · Regular · 1 file │ used by My-Look
   ▸ Sans serif                   1 font · 0 active           │
   ▸ Symbols and glyphs           1 font · 0 active           │ [Space] deactivates its 1 font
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
 [Space] Deactivate  [A] Activate missing (1)  [Ctrl+S] Save  [.] More         [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Fonts tab, row 10, `▸ Cullet Mono  ● active · My-Look · Regula…`.*

Enter on a style opens its full detail. Under Symbols and glyphs, the person opens Noto Color Emoji's one style, which My-Look's font set names but which never draws. Its detail says why: the file belongs to user 1000, and the trust rule takes only a file that root owns in a folder nobody else can write. So the font is not active, and no key on this screen activates it. The detail also notes that a package installed the same file under `/usr/share/fonts/noto`.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 NotoColorEmoji.ttf  Noto Color Emoji Regular, version 2.37

   File        /usr/local/share/fonts/NotoColorEmoji.ttf   system folder
   Kind        OpenType, outline, proportional · belongs to color emoji
   Covers      3000 characters, and no script in full
   Sizes       any size, since it has outlines
   State       ○ not active · fails trust
   Trust       fails: /usr/local/share/fonts/NotoColorEmoji.ttf: the file belongs to user 1000, and
               only root may own it.
   Duplicate   a package installed the same file as /usr/share/fonts/noto/NotoColorEmoji.ttf
   Used by     My-Look

 The trust rule: root owns the file and each folder above it, and nobody else can write them.













────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Back  [F1] Help  [Ctrl+F] Find                                                      [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Fonts tab.*

The person also keeps a font of their own, Mine, in `~/.local/share/fonts`, and it sits under Sans serif. vtium reads only system fonts, so the detail says that Mine is not usable yet, and Enter offers to install it as one and activate it. Space on Mine in the list, or on its family, offers the same.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Mine-Regular.ttf  Mine Regular, version 2.37

   File        /home/user/.local/share/fonts/Mine-Regular.ttf   your folder
   Kind        OpenType, outline, proportional
   Covers      3000 characters: Latin
   Sizes       any size, since it has outlines
   State       not usable yet
               This font is in your own folder. vtium uses a font from there once you install it as
               a system font.
   Used by     no look
















────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Back  [Enter] Install and activate  [F1] Help  [Ctrl+F] Find                        [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Fonts tab.*

The question lists what the install copies where, and the install waits for Save. `[y]` installs Mine and activates the copy, `[n]` only installs it, and either answer is one change to the document, which Ctrl+Z takes back before Save. Save then copies the font through sudo with the rest of the configuration. The book's fixture machine installs nothing, so this screen is the screen golden `fonts-system-font-100x30` instead. It is drawn on the screen goldens' own machine, whose top row names no configuration and counts one change and one problem. The person has no use for Mine on the console today, so Esc cancels and the document does not change.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help           ● 1 not saved · 1 problem
────────────────────────────────────────────────────────────────────────────────────────────────────
 Mine-Regular.ttf  Mine Regular, version 2.37

   File        /home/user/.local/share/fonts/Mine-Regular.ttf   your folder
   Kind        OpenType, outline, proportional
   Covers      3000 characters: Latin
   Sizes       any size, since it has outlines
   State       not usable yet
               This font is in your own folder. vtium uses a font from there once you install it as
               a system font.
   ┌ Install as a system font ──────────────────────────────────────────────────────────────────┐
   │ Copy Mine-Regular.ttf to /usr/local/share/fonts/Mine-Regular.ttf.                          │
   │                                                                                            │
   │ Nothing is copied yet. [Ctrl+S] Save copies the font with sudo, and [Ctrl+Z] takes this    │
   │ change back before then.                                                                   │
   └────────────────────────────────────────────────────────────────────────────────────────────┘










 Install Mine-Regular.ttf as a system font and activate it?
────────────────────────────────────────────────────────────────────────────────────────────────────
 [y] Install and activate  [n] Install only  [Esc] Cancel
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Fonts tab. The screen golden `crates/vtium-config/tests/screens/fonts-system-font-100x30.txt`.*

## Changing My-Look's size

Alt+L opens Looks, and Enter on My-Look opens its card. Each line of the card holds one choice. The highlighted line shows ◂ ▸ where it has choices to step through, and Enter opens them in a list box under the line. The lines under the card name each font of My-Look's font set with its state. Terminus, in `ter-u16n.otb`, offers `[A] Activate`, and [chapter 10](10-problems-and-fonts.md) comes back to it. The action bar offers `[f] Fix` for the card's problem, and `[t] Try live`.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 My-Look                                                               used by the terminal console

   Name           My-Look
   Font set       cullet-mono
   Size           10 pt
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

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 5, `Name  My-Look`.*

Down moves to Font set, and Enter opens its list box. Its first line leaves the font set to vtium.conf's own `font-name`, and padnoir's vtium.conf names none. The font sets that vtium can read follow, then the fonts built into vtium, with ● at the one My-Look uses now. The person wants to keep cullet-mono, so Esc closes the list box and changes nothing.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 My-Look                                                               used by the terminal console

   Name           My-Look
   Font set       cullet-mono
   Size          ┌─────────────────────────┐
   Color scheme  │ ○ none, from vtium.conf │
   vtlook        │ ● cullet-mono           │
   Pointer theme │ ○ minspec-16            │ vtium.conf
                 │ ○ proof                 │
 A size applies w│ ○ tiny5                 │
                 │ ○ unifont, built in     │
 Fonts by role   │ ○ unscii-8, built in    │                       1 font not active · [A] Activate
   Text          └─────────────────────────┘                     ● active
   Text           /usr/share/fonts/misc/ter-u16n.otb             ○ not active  [A] activates it
   Text           /usr/local/share/fonts/NotoColorEmoji.ttf      ○ not active · fails trust  [Enter
   Text           Symbols Nerd Font Mono                         ✗ missing  [Enter] says why










────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Pick  [Esc] Back  [F1] Help  [Ctrl+F] Find                                        [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 9, `● cullet-mono`.*

Down moves to Size, and Enter opens the sizes that My-Look's fonts can draw. An outline font offers vtium-config's usual sizes, from 6 pt to 32 pt. The person moves down to 11 pt.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 My-Look                                                               used by the terminal console

   Name           My-Look
   Font set       cullet-mono
   Size           10 pt
   Color scheme  ┌──────────────────────────────┐
   vtlook        │ ○ automatic, from vtium.conf │
   Pointer theme │ ○ automatic                  │m.conf
                 │ ○ 6 pt                       │
 A size applies w│ ○ 7 pt                       │
                 │ ○ 8 pt                       │
 Fonts by role   │ ○ 9 pt                       │                  1 font not active · [A] Activate
   Text          │ ● 10 pt                      │                ● active
   Text          │ ○ 11 pt                      │otb             ○ not active  [A] activates it
   Text          │ ○ 12 pt                      │rEmoji.ttf      ○ not active · fails trust  [Enter
   Text          │ ○ 13 pt                      │                ✗ missing  [Enter] says why
                 │ ○ 14 pt                      │
                 │ ○ 16 pt                      │
                 │ ○ 18 pt                      │
                 │ ○ 20 pt                      │
                 │ ○ 24 pt                      │
                 │ ○ 28 pt                      │
                 │ ○ 32 pt                      │
                 └──────────────────────────────┘


────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Pick  [Esc] Back  [F1] Help  [Ctrl+F] Find                                        [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 16, `○ 11 pt`.*

Enter keeps 11 pt and closes the list box. That is one change. The top row now marks padnoir with ● and counts one change not saved. A size applies when vtium starts again on a VT, so the console still draws 10 pt.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 My-Look                                                               used by the terminal console

   Name           My-Look
   Font set       cullet-mono
   Size           11 pt                                                                       ◂ ▸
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

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 7, `Size  11 pt  ◂ ▸`.*

Esc goes back to the list and keeps the change. In a terminal of 80×25, the top row's facts get shorter, so that the menus and the tabs never move. The name goes first, and then the words, down to `● 1 · 4 problems`. Each count opens what it counts: a click on "1 not saved" opens Show changes, and a click on "4 problems" the Problems screen.

```text
 File ▾  Actions ▾ │ Fonts Effects Looks Flow Settings Help     ● 1 · 4 problems
────────────────────────────────────────────────────────────────────────────────
 Looks                    │ My-Look                used by the terminal console
   My-Look · 3 fonts not… │
 Font sets                │ Font set       cullet-mono
   broken                 │ Size           11 pt
   cullet-mono            │ Color scheme   vga
   latin1                 │ vtlook         No filter
   minspec-16             │ Pointer theme  vtium's own pictures, from vtium.con
   proof                  │ Fonts          ○ 3 fonts not active
   tiny5                  │                [Enter] says which and why
 Color schemes            │
   legacy                 │ ┌ as the console draws it ────────────────────────┐
   vga                    │ │user@desk:~/notes$ ls -l                         │
   nord                   │ │drwxr-xr-x  2 user user 4096 Nov 10 09:12 drafts │
   solarized              │ │-rw-r--r--  1 user user 1823 Nov 10 09:14 plan.tx│
   solarized-black        │ │-rwxr-xr-x  1 user user  512 Nov  9 17:40 build.s│
   solarized-white        │ │user@desk:~/notes$ colors                        │
   soft-black             │ │red green yellow magenta cyan white              │
   base16-dark            │ │grey red green yellow magenta cyan white         │
   base16-light           │ │Bold text and italic text beside plain text.     │
   paper                  │ └─────────────────────────────────────────────────┘
   dusk                   │ The console draws this in its current font; a size…
────────────────────────────────────────────────────────────────────────────────
 [Enter] Open  [n] New  [Ctrl+S] Save  [.] More            [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 4, `My-Look · 3 fonts not…`. Drawn at 80×25.*

## Undo and Redo

On the list, Alt+F opens File, and the menu names the change Undo would take back. Ctrl+Z works without the menu.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 4 problems
┌──────────────────────────────────────────┐────────────────────────────────────────────────────────
│ New…                                     │                           used by the terminal console
│ Open                                   › │
├──────────────────────────────────────────┤       cullet-mono
│ Undo font-size = 11 in My-Look  Ctrl+Z   │       11 pt
│ Redo · nothing to redo          Ctrl+Y   │heme   vga
├──────────────────────────────────────────┤       No filter
│ Save…                           Ctrl+S   │theme  vtium's own pictures, from vtium.conf
│ Show changes                             │       ○ 3 fonts not active
│ Problems                         Alt+P   │       [Enter] says which and why
│ Edit as text…                            │
├──────────────────────────────────────────┤ console draws it ────────────────────────────────────┐
│ Revert to saved…                         │sk:~/notes$ ls -l                                     │
│ History                                › │r-x  2 user user 4096 Nov 10 09:12 drafts             │
├──────────────────────────────────────────┤r--  1 user user 1823 Nov 10 09:14 plan.txt           │
│ Quit                                 q   │r-x  1 user user  512 Nov  9 17:40 build.sh           │
└──────────────────────────────────────────┘sk:~/notes$ colors                                    │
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
 [Esc] Close  [Enter] Pick                                                [F10] Menu  [Ctrl+C] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. In the menu, bold and underlined, N of New…, O of Open, U of Undo, S of Save… and c of Show changes. Also P of Problems, E of Edit as text…, R of Revert to saved…, H of History and Q of Quit. Highlighted: the File menu, row 3, `New…`.*

Esc closes the menu, and Ctrl+Z takes the size back. The card beside the list shows 10 pt again, the top row loses its ●, and the message line says what Undo did.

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
 Pointer themes                   │ └─────────────────────────────────────────────────────────────┘
   vtium's own pictures           │ The console draws this in its current font; a size takes effec…
 Undid font-size = 11 in My-Look. [Ctrl+Y] redoes it.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Open  [n] New  [r] Remove  [?] Search  [Ctrl+S] Save  [.] More        [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 4, `My-Look · 3 fonts not active`.*

The File menu now offers "Redo font-size = 11 in My-Look", and Ctrl+Y puts 11 pt back. The message line says "Redid font-size = 11 in My-Look. [Ctrl+Z] undoes it.", and the top row counts one change not saved again.

## Trying a font on the console

The person wants to see the change on the console before saving it. With My-Look highlighted in the Looks list, `t`, or Actions › Try live, tries the look on this console: its font set at its size, 11 pt. A trial goes ahead even where the console already draws the font set, at its size or another. Only a problem of the configuration stops it. My-Look still has 3 fonts that are not active, so the message line says "3 fonts of the look My-Look are not active. [f] Fix on the look's card activates them." Once the draft activates them, the trial draws them before Save.

To see how a trial works, the person goes to Fonts, opens Monospace and DejaVu Sans Mono, highlights its Regular style and presses `t`. The console draws DejaVu Sans Mono for 10 seconds. The countdown is a small sheet, so the screen stays in sight.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Show: All fonts ▾                         7 fonts · 4 active │ DejaVu Sans Mono Regular
 ○ not all active · Activate missing fonts (1)                │
 ▾ Bitmap                         3 fonts · 2 active          │ file    DejaVuSansMono.ttf
   ▸ OpenType bitmaps             1 font · 0 active           │ folder  /usr/share/fonts/TTF
   ▸ Built into vtium             2 fonts · 2 active          │ kind    outline, monospaced, box d…
 ▾ Outline                        4 fonts · 2 active          │ covers  Latin, Greek, Cyrillic
   ▾ Monospace                    2 fonts · 2 active          │ sizes   any
     ▸ Cullet Mono                ● active · My-Look · Regula…│ state   ● active
     ▾ DejaVu Sans Mono           ● active · Regular · 1 file │ trust   trusted
       Regular  DejaVuSansMono.t… ● active                    │ set by  batch.conf lists it.
   ▾ Sans serif                   1 font · 0 active           │ used by no look
     ▾ Mine                       not usable yet · Regular · …│
       Regular  Mine-Regular.ttf  not usable yet              │ This terminal shows no pictures.
   ▾ Symbols and glyphs           1 font · 0 active           │
     ▾ Noto Color Emoji           ○ not active · fails trust …│
       Regular  NotoColorEmoji.t… ○ not active · fails trust  │
┌ sample characters ────────────────────────────────────────┐ │
│                                                           │ │
│                                                           │ │
│                                                           │ │
│                                                           │ │
│                        ┌ Try live ───────────────────────────────────────────────────────────────┐
│                        │ Trying DejaVuSansMono.ttf on this console: 10 s left.                   │
│                        │ [k] keeps it for this session; any other key, or the end, puts it back. │
│                        └─────────────────────────────────────────────────────────────────────────┘
└───────────────────────────────────────────────────────────┘ │
────────────────────────────────────────────────────────────────────────────────────────────────────
 [k] Keep  [any other key] Put back                                                   [Ctrl+C] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Fonts tab, row 12, `Regular  DejaVuSansMono.t…  ● active`.*

`k` would keep the font on the console until vtium-config quits. The person presses Esc instead, and the message line says "The console shows cullet-mono again." A trial is a preview and never a change, so the document is as it was and the top row still counts one change.

### When Try live cannot run

Try live needs a vtium console with `allow-font-ops` on, and padnoir's console is one. Elsewhere `t` says why it cannot run, in one line on the message row, and F1 opens the rest of the reason. The Actions menu greys Try live out, with a short reason after a dot.

- In an ssh session from another machine, or any terminal that is not a vtium console, the line reads "Try live is off: this terminal is not a vtium console. [F1] says more."
- On a vtium console whose `allow-font-ops` is off, it reads "Try live is off: allow-font-ops is off. Settings › Running vtium turns it on."
- On a font the console will not take, such as one activated since the person logged in, it reads "The console refused DejaVuSansMono.ttf: it takes only trusted system fonts. [F1] says more."

## Quitting

`q` quits at once and asks nothing, because the draft already holds the change. One line on the shell says that the change waits:

`vtium-config: padnoir has 1 change, not saved. vtium config tui opens it again.`

Where it leaves you: vtium-config has quit, and padnoir holds one change not saved, `font-size = 11` in My-Look: `padnoir ● 1 not saved · 4 problems`. The console draws cullet-mono at 10 pt, and History is empty.
