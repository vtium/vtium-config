# Choosing a font and its size

Where this chapter starts: padnoir is open on the Fonts tab, the same as the installed file: `padnoir · 4 problems`. My-Look draws cullet-mono at 10 pt, and History is empty.

The person finds 10 pt small on padnoir's display and wants Cullet Mono one size larger. Before changing the size, they look at the fonts the machine has.

## Looking through the fonts

The Fonts tab lists the fonts as a tree, which [chapter 1](01-first-run.md) introduced: bitmap or outline, then the class, then the family, then its styles. Enter or Right opens a node, and Left or Esc closes it again. The pane at the right describes the highlighted row without Enter.

Space activates fonts or deactivates them, but only a family or a single style. The person highlights the Monospace class and presses Space, and the message line says why nothing happens. A class can hold hundreds of fonts, and a font set never needs every one of them.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Show: All fonts ▾                         6 fonts · 3 active │ Monospace
 ○ not all active · Activate needed fonts (1)                 │
 ▾ Bitmap                         2 fonts · 1 active          │ kind    Outline
   ▸ OpenType bitmaps             1 font · 0 active           │ fonts   2 fonts · 2 active
   ▸ Built into vtium             1 font · 1 active           │ has     2 families
 ▾ Outline                        4 fonts · 2 active          │
   ▸ Monospace                    2 fonts · 2 active          │ [Space] activates a family or one
   ▸ Sans serif                   1 font · 0 active           │ style, not a whole group, so a font
   ▸ Symbols and glyphs           1 font · 0 active           │ set never takes in every font of a
 ▾ Not installed                  named by a font set         │ kind. [Enter] opens the group.
   Symbols Nerd Font Mono         ✗ missing · My-Look         │
  ─────────────────────────────────────────────────────────── │
 ▸ Active fonts                   3 fonts                     │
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
 [A] Activate needed (1)  [Ctrl+F] Search  [Ctrl+S] Save  [.] More             [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Fonts tab, row 9, `▸ Monospace  2 fonts · 2 active`.*

Right opens Monospace, and Right again moves to its first family, Cullet Mono. The family's row shows its mark, the look that uses it and its styles. Cullet Mono is vtium's own font, active and used by My-Look. The pane says what Space would do here: deactivate the family's one file. Space on a family acts on every file of it that passes the trust rule. So a font set draws the family's real Bold and Italic instead of making them up. The person wants to keep Cullet Mono, so they leave it as it is.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Show: All fonts ▾                         6 fonts · 3 active │ Cullet Mono
 ○ not all active · Activate needed fonts (1)                 │
 ▾ Bitmap                         2 fonts · 1 active          │ kind    Outline
   ▸ OpenType bitmaps             1 font · 0 active           │ class   Monospace
   ▸ Built into vtium             1 font · 1 active           │ styles  Regular
 ▾ Outline                        4 fonts · 2 active          │ files   1 file
   ▾ Monospace                    2 fonts · 2 active          │ state   ● active
     ▸ Cullet Mono                ● active · My-Look · Regula…│ trust   trusted
     ▸ DejaVu Sans Mono           ● active · Regular · 1 file │ used by My-Look
   ▸ Sans serif                   1 font · 0 active           │
   ▸ Symbols and glyphs           1 font · 0 active           │ [Space] deactivates its 1 font
 ▾ Not installed                  named by a font set         │
   Symbols Nerd Font Mono         ✗ missing · My-Look         │ This terminal shows no pictures.
  ─────────────────────────────────────────────────────────── │
 ▸ Active fonts                   3 fonts                     │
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
 [Space] Deactivate  [A] Activate needed (1)  [Ctrl+S] Save  [.] More          [F10] Menu  [q] Quit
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
   Sizes       any size, because the font has outlines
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
   Sizes       any size, because the font has outlines
   State       not usable yet
               This font is in your own folder. vtium uses the font only after you install it as a
               system font.
   Used by     no look
















────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Back  [Enter] Install and activate  [F1] Help  [Ctrl+F] Find                        [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Fonts tab.*

The question lists what the install copies where, and the install waits for Save. `[y]` installs Mine and activates the copy, `[n]` only installs it, and either answer is one change to the document, which Ctrl+Z takes back before Save. Save then copies the font through sudo with the rest of the configuration. The book's fixture machine installs nothing, so this screen is the screen baseline `fonts-system-font-100x30` instead. It is drawn on the screen baselines' own machine, whose top row names no configuration and counts one change and one problem. The person has no use for Mine on the console today, so Esc cancels and the document does not change.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help           ● 1 not saved · 1 problem
────────────────────────────────────────────────────────────────────────────────────────────────────
 Mine-Regular.ttf  Mine Regular, version 2.37

   File        /home/user/.local/share/fonts/Mine-Regular.ttf   your folder
   Kind        OpenType, outline, proportional
   Covers      3000 characters: Latin
   Sizes       any size, because the font has outlines
   State       not usable yet
               This font is in your own folder. vtium uses the font only after you install it as a
               system font.
   ┌ Install as a system font ──────────────────────────────────────────────────────────────────┐
   │ Copy Mine-Regular.ttf to /usr/local/share/fonts/Mine-Regular.ttf.                          │
   │                                                                                            │
   │ Nothing is copied yet. [Ctrl+S] Save copies the font with sudo. Before then, [Ctrl+Z]      │
   │ undoes the change.                                                                         │
   └────────────────────────────────────────────────────────────────────────────────────────────┘










 Install Mine-Regular.ttf as a system font and activate it?
────────────────────────────────────────────────────────────────────────────────────────────────────
 [y] Install and activate  [n] Install only  [Esc] Cancel
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Fonts tab. The screen baseline `crates/vtium-config/tests/screens/fonts-system-font-100x30.txt`.*

## Changing My-Look's size

Alt+L opens Looks, where My-Look follows vtium's three built-in looks, and Enter on My-Look opens its card. Each line of the card holds one choice, down to `Smallest cell`, the look's `min-cell`, which My-Look leaves at any. The highlighted line shows ◂ ▸ where it has choices to step through, and Enter opens them in a list box under the line. The lines under the card name each font of My-Look's font set with its state. Terminus, in `ter-u16n.otb`, offers `[A] Activate`, and [chapter 10](10-problems-and-fonts.md) comes back to it. The action bar offers `[f] Fix` for the card's problem, and `[u] Use`.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 My-Look                                                   The display group console uses this look

   Name           My-Look
   Font set       cullet-mono
   Size           10 pt
   Color scheme   vga
   vtlook         No filter
   Pointer theme  vtium's own pictures, from vtium.conf
   Smallest cell  any
 Save applies a new size to the consoles at once.

 Fonts by role                                                     1 font not active · [A] Activate
   Text           Cullet Mono                                    ● active
   Text           /usr/share/fonts/misc/ter-u16n.otb             ○ not active  [A] activates the f…
   Text           /usr/local/share/fonts/NotoColorEmoji.ttf      ○ not active · fails trust  [Ente…
   Text           Symbols Nerd Font Mono                         ✗ missing  [Enter] says why










────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Choose  [Esc] Back, keep changes  [A] Activate  [f] Fix  [u] Use  [.] More        [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 5, `Name  My-Look`.*

Down moves to Font set, and Enter opens its list box. Its first line leaves the font set to vtium.conf's own `font-name`, and padnoir's vtium.conf names none. The font sets that vtium can read follow, then `vtium-builtin`, the font built into vtium, and ● marks the one My-Look uses now. The person wants to keep cullet-mono, so Esc closes the list box and changes nothing.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 My-Look                                                   The display group console uses this look

   Name           My-Look
   Font set       cullet-mono
   Size          ┌───────────────────────────┐
   Color scheme  │ ○ none, from vtium.conf   │
   vtlook        │ ● cullet-mono             │
   Pointer theme │ ○ minspec-16              │tium.conf
   Smallest cell │ ○ proof                   │
 Save applies a n│ ○ tiny5                   │ce.
                 │ ○ vtium-builtin, built in │
 Fonts by role   └───────────────────────────┘                     1 font not active · [A] Activate
   Text           Cullet Mono                                    ● active
   Text           /usr/share/fonts/misc/ter-u16n.otb             ○ not active  [A] activates the f…
   Text           /usr/local/share/fonts/NotoColorEmoji.ttf      ○ not active · fails trust  [Ente…
   Text           Symbols Nerd Font Mono                         ✗ missing  [Enter] says why










────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Pick  [Esc] Back  [Ctrl+F] Search  [F1] Help                                      [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 9, `● cullet-mono`.*

Down moves to Size, and Enter opens the sizes that My-Look's fonts can draw. An outline font offers vtium-config's usual sizes, from 6 pt to 32 pt. The person moves down to 11 pt.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 My-Look                                                   The display group console uses this look

   Name           My-Look
   Font set       cullet-mono
   Size           10 pt
   Color scheme  ┌──────────────────────────────┐
   vtlook        │ ○ automatic, from vtium.conf │
   Pointer theme │ ○ automatic                  │m.conf
   Smallest cell │ ○ 6 pt                       │
 Save applies a n│ ○ 7 pt                       │
                 │ ○ 8 pt                       │
 Fonts by role   │ ○ 9 pt                       │                  1 font not active · [A] Activate
   Text          │ ● 10 pt                      │                ● active
   Text          │ ○ 11 pt                      │otb             ○ not active  [A] activates the f…
   Text          │ ○ 12 pt                      │rEmoji.ttf      ○ not active · fails trust  [Ente…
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
 [Enter] Pick  [Esc] Back  [Ctrl+F] Search  [F1] Help                                      [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 16, `○ 11 pt`.*

Enter keeps 11 pt and closes the list box. That is one change. The top row now marks padnoir with ● and counts one change not saved. The line under the card says when the size applies: a Save applies it to the running consoles at once, and until then the console still draws 10 pt.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 My-Look                                                   The display group console uses this look

   Name           My-Look
   Font set       cullet-mono
   Size           11 pt                                                                       ◂ ▸
   Color scheme   vga
   vtlook         No filter
   Pointer theme  vtium's own pictures, from vtium.conf
   Smallest cell  any
 Save applies a new size to the consoles at once.

 Fonts by role                                                     1 font not active · [A] Activate
   Text           Cullet Mono                                    ● active
   Text           /usr/share/fonts/misc/ter-u16n.otb             ○ not active  [A] activates the f…
   Text           /usr/local/share/fonts/NotoColorEmoji.ttf      ○ not active · fails trust  [Ente…
   Text           Symbols Nerd Font Mono                         ✗ missing  [Enter] says why










────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Choose  [Esc] Back, keep changes  [A] Activate  [f] Fix  [u] Use  [.] More        [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 7, `Size  11 pt  ◂ ▸`.*

Esc goes back to the list and keeps the change. In a terminal of 80×25, the top row's facts get shorter, so that the menus and the tabs never move. The name goes first, and then the words, down to `● · 4 problems`. Each count opens what it counts: a click on "1 not saved" in the full row opens Show changes, and a click on "4 problems" the Problems screen.

```text
 File ▾  Actions ▾ │ Fonts Effects Looks Flow Settings Help       ● · 4 problems
────────────────────────────────────────────────────────────────────────────────
 Looks                    │ My-Look    The display group console uses this look
   default · built in     │
   vt-console · built in  │ Font set       cullet-mono
   builtin · built in     │ Size           11 pt
   My-Look · 1 font miss… │ Color scheme   vga
 Font sets                │ vtlook         No filter
   broken                 │ Pointer theme  vtium's own pictures, from vtium.co…
   cullet-mono · 1 font … │ Smallest cell  any
   latin1                 │ Fonts          ○ 1 font missing, 2 not active
   minspec-16             │                [Enter] says which and why
   proof                  │ ┌ drawn in the console's current font ────────────┐
   tiny5                  │ │user@desk:~/notes$ ls -l                         │
 Color schemes            │ │drwxr-xr-x  2 user user 4096 Nov 10 09:12 drafts │
   legacy                 │ │-rw-r--r--  1 user user 1823 Nov 10 09:14 plan.tx│
   vga                    │ │-rwxr-xr-x  1 user user  512 Nov  9 17:40 build.s│
   nord                   │ │user@desk:~/notes$ colors                        │
   solarized              │ │red green yellow magenta cyan white              │
   solarized-black        │ │grey red green yellow magenta cyan white         │
   solarized-white        │ │Bold text and italic text beside plain text.     │
   soft-black             │ └─────────────────────────────────────────────────┘
   base16-dark            │ Pictures need a terminal with kitty graphics.
────────────────────────────────────────────────────────────────────────────────
 [Enter] Open  [n] New  [Ctrl+S] Save  [.] More            [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 7, `My-Look · 1 font miss…`. Drawn at 80×25.*

## Undo and Redo

On the list, Alt+F opens File, and the menu names the change Undo would take back. Ctrl+Z works without the menu.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 4 problems
┌──────────────────────────────────────────┐────────────────────────────────────────────────────────
│ New…                                     │               The display group console uses this look
│ Open                                   › │
├──────────────────────────────────────────┤       cullet-mono
│ Undo font-size = 11 in My-Look  Ctrl+Z   │       11 pt
│ Redo · nothing to redo          Ctrl+Y   │heme   vga
├──────────────────────────────────────────┤       No filter
│ Save…                           Ctrl+S   │theme  vtium's own pictures, from vtium.conf
│ Show changes                             │ cell  any
│ Problems                         Alt+P   │       ○ 1 font missing, 2 not active
│ Edit as text…                            │       [Enter] says which and why
├──────────────────────────────────────────┤in the console's current font ────────────────────────┐
│ Revert to saved…                         │sk:~/notes$ ls -l                                     │
│ History                                › │r-x  2 user user 4096 Nov 10 09:12 drafts             │
├──────────────────────────────────────────┤r--  1 user user 1823 Nov 10 09:14 plan.txt           │
│ Quit                                 q   │r-x  1 user user  512 Nov  9 17:40 build.sh           │
└──────────────────────────────────────────┘sk:~/notes$ colors                                    │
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
 [Esc] Close  [Enter] Pick                                                     [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. In the menu, bold and underlined, N of New…, O of Open, U of Undo, S of Save… and c of Show changes. Also P of Problems, E of Edit as text…, R of Revert to saved…, H of History and Q of Quit. Highlighted: the File menu, row 3, `New…`.*

Esc closes the menu, and Ctrl+Z takes the size back. The card beside the list shows 10 pt again, the top row loses its ●, and the message line says what Undo did.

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
   dusk                           │ └─────────────────────────────────────────────────────────────┘
   loose                          │ Pictures need a terminal with kitty graphics.
 Undid font-size = 11 in My-Look. [Ctrl+Y] redoes it.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Open  [n] New  [r] Remove  [c] Copy  [Ctrl+S] Save  [.] More          [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 7, `My-Look · 1 font missing, 2 n…`.*

The File menu now offers "Redo font-size = 11 in My-Look", and Ctrl+Y puts 11 pt back. The message line says "Redid font-size = 11 in My-Look. [Ctrl+Z] undoes it.", and the top row counts one change not saved again.

## Using the look on the console

The person wants to see the change on the console before saving it. With My-Look highlighted in the Looks list, `u` (Use) applies the look to this console at once: its font set at its size, 11 pt. Use goes ahead even where the console already draws the font set, at its size or another. Only a problem of the configuration stops it. My-Look still has 3 fonts that are not active, so the message line says "3 fonts of the look My-Look are not active. [f] Fix on the look's card activates them." Once the draft activates them, Use draws them before Save.

Once the console draws the look, the message row asks "Keep this look? [Enter] Keep  [Esc] Go back  (10 s)" and counts down. Esc, any other key or the end of the countdown puts the console back as it was, and nothing is written: the draft and vtium.conf stay as they were. Enter within the countdown makes My-Look the look of the console's terminal, as one change, and opens Save's review at once. One Save then makes the look saved and in use. Save writes the whole draft, so its review lists the change to 11 pt as well. If the person leaves Save, or the save fails, the console goes back and the change stays in the draft. [Chapter 3](03-saving.md) goes through Save.

The Fonts and Effects tabs preview a font or an effect and send nothing to the console. A font reaches the console only through a look that is used.

### When Use cannot run

Use needs a vtium console with `allow-font-ops` on, and padnoir's console is one. Elsewhere `u` says why it cannot run, in one line on the message row, and F1 opens the rest of the reason.

- In an ssh session from another machine, or any terminal that is not a vtium console, the line reads "Use is off: this terminal is not a vtium console. [F1] says more."
- On a vtium console whose `allow-font-ops` is off, it reads "Use is off: allow-font-ops is off. Turn it on in Settings › Fonts and text."
- On a look whose font the console will not take, it reads "The console kept cullet-mono and did not take DejaVuSansMono.ttf. [F1] says more."

## Quitting

`q` asks first, because one change is not saved: "1 change is not saved. If you quit, the draft keeps the change.", with `[s] Save, then quit  [Esc] Cancel  [q] Quit` on the action bar. The person presses `q` again, and vtium-config quits. The draft already holds the change, and one line on the shell says that it waits:

`vtium-config: padnoir has 1 change that is not saved. Run vtium config tui to open padnoir again.`

Where it leaves you: vtium-config has quit, and padnoir holds one change not saved, `font-size = 11` in My-Look: `padnoir ● 1 not saved · 4 problems`. The console draws cullet-mono at 10 pt, and History is empty.
