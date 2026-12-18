# Choosing a font and its size

Where this chapter starts: padnoir is open on the Fonts tab, the same as the installed file: `padnoir · 3 problems`. My-Look draws cullet-mono at 10 pt, and History is empty.

The person finds 10 pt small on padnoir's display and wants Cullet Mono one size larger. Before changing the size, they look at the fonts the machine has.

## Looking through the fonts

Fonts opens on Fonts for text. The person switches Show to File types to see the files and styles in each family. Enter or Right opens a node, and Left or Esc closes it again. The pane at the right describes the highlighted row without Enter.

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
 [Ctrl+F] Search  [Enter] Open  [Ctrl+S] Save  [.] More                       [F10] Menu  [q] Quit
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
 [Space] Deactivate  [Ctrl+F] Search  [Enter] Open  [Ctrl+S] Save  [.] More   [F10] Menu  [q] Quit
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

The person keeps Mine in `~/.local/share/fonts`. Pressing Space on Mine adds it to the draft. Save will copy it to the system font folder and activate that copy. Another Space before Save cancels both steps. To see what the copy involves, the person opens the style under Sans serif and presses Enter on its detail.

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

The question lists what the install copies where, and the install waits for Save. `[y]` installs Mine and activates the copy, `[i]` only installs it, and either answer is one change to the document, which Ctrl+Z takes back before Save. Save then copies the font through sudo with the rest of the configuration. The book's fixture machine installs nothing, so this screen is the screen baseline `fonts-system-font-100x30` instead. It is drawn on the screen baselines' own machine, whose top row names no configuration and counts one change and one problem. The person has no use for Mine on the console today, so Esc cancels and the document does not change.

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

Alt+L opens Looks. My-Look, the look this console uses, heads the list. Enter opens its card with Name highlighted. The card shows the font set `cullet-mono` and its text font, Cullet Mono. The person can choose another set directly or use Text font to find a set by its family. The Fonts tab manages installation and activation.

`[e] Edit set` changes individual roles. `▸ More details` shows each font's role and state, the pointer theme, and the smallest cell. Terminus offers `[A] Activate` there, as [chapter 10](10-problems-and-fonts.md) shows. The card's top line offers `[u] Try it now` on a vtium console.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 My-Look · [u] Try it now
   Used by        console
   Name           My-Look
   Font set       cullet-mono
   Text font      Cullet Mono
   Size           10 pt
   Color scheme   vga
   Effects        No filter
   ▸ More details
 Save gives the consoles a new size at once.
 ┌ drawn in the console's current font ───────────────────────────────────────────────────────────┐
 │user@desk:~/notes$ ls -l                                                                        │
 │drwxr-xr-x  2 user user 4096 Nov 10 09:12 drafts                                                │
 │-rw-r--r--  1 user user 1823 Nov 10 09:14 plan.txt                                              │
 │-rwxr-xr-x  1 user user  512 Nov  9 17:40 build.sh                                              │
 │user@desk:~/notes$ colors                                                                       │
 │red green yellow magenta cyan white                                                             │
 │grey red green yellow magenta cyan white                                                        │
 │Bold text and italic text beside plain text.                                                    │
 │┌──────────┬──────────┐                                                                         │
 ││ name     │ size     │                                                                         │
 │├──────────┼──────────┤                                                                         │
 ││ plan.txt │ 1.8 KiB  │                                                                         │
 │└──────────┴──────────┘                                                                         │
 │Accents: café, naïve, Ångström, Straße, žluťoučký                                               │
 └────────────────────────────────────────────────────────────────────────────────────────────────┘
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Choose  [e] Edit set  [Esc] Back  [A] Activate  [f] Fix  [Ctrl+S] Save  [.] More  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 5, `Name  My-Look`.*

Down moves from Name to Font set, and Enter opens its list box. Its first line leaves the font set to vtium.conf's own `font-name`, and padnoir's vtium.conf names none. The font sets that vtium can read follow, then `vtium-builtin`, the font built into vtium, and ● marks the one My-Look uses now. The person wants to keep cullet-mono, so Esc closes the list box and changes nothing.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 My-Look · [u] Try it now
   Used by        console
   Name           My-Look
   Font set       cullet-mono
                 ┌────────────────────────────┐
                 │ ○ same as every look: none │
                 │ ● cullet-mono              │
                 │ ○ minspec-16               │
                 │ ○ proof                    │
                 │ ○ tiny5                    │
                 │ ○ vtium-builtin, built in  │
                 └────────────────────────────┘
 │drwxr-xr-x  2 user user 4096 Nov 10 09:12 drafts                                                │
 │-rw-r--r--  1 user user 1823 Nov 10 09:14 plan.txt                                              │
 │-rwxr-xr-x  1 user user  512 Nov  9 17:40 build.sh                                              │
 │user@desk:~/notes$ colors                                                                       │
 │red green yellow magenta cyan white                                                             │
 │grey red green yellow magenta cyan white                                                        │
 │Bold text and italic text beside plain text.                                                    │
 │┌──────────┬──────────┐                                                                         │
 ││ name     │ size     │                                                                         │
 │├──────────┼──────────┤                                                                         │
 ││ plan.txt │ 1.8 KiB  │                                                                         │
 │└──────────┴──────────┘                                                                         │
 │Accents: café, naïve, Ångström, Straße, žluťoučký                                               │
 └────────────────────────────────────────────────────────────────────────────────────────────────┘
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Pick  [Esc] Back  [Ctrl+F] Search  [F1] Help  [Ctrl+S] Save                       [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 9, `● cullet-mono`.*

Two presses of Down move past Text font to Size, and Enter opens the sizes that My-Look's fonts can draw. An outline font offers vtium-config's usual sizes, from 6 pt to 32 pt. The person moves down to 11 pt.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 My-Look · [u] Try it now
   Used by        console
   Name           My-Look
   Font set       cullet-mono
   Text font      Cullet Mono
   Size           10 pt
                 ┌─────────────────────────────────┐
                 │ ○ same as every look: automatic │
                 │ ○ automatic                     │
                 │ ○ 6 pt                          │
                 │ ○ 7 pt                          │
                 │ ○ 8 pt                          │
                 │ ○ 9 pt                          │
                 │ ● 10 pt                         │
                 │ ○ 11 pt                         │
                 │ ○ 12 pt                         │
                 │ ○ 13 pt                         │
                 │ ○ 14 pt                         │
                 │ ○ 16 pt                         │
                 │ ○ 18 pt                         │
                 │ ○ 20 pt                         │
                 │ ○ 24 pt                         │
                 │ ○ 28 pt                         │
                 │ ○ 32 pt                         │
                 └─────────────────────────────────┘
 └────────────────────────────────────────────────────────────────────────────────────────────────┘
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Pick  [Esc] Back  [Ctrl+F] Search  [F1] Help  [Ctrl+S] Save                       [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 17, `○ 11 pt`.*

Enter keeps 11 pt and closes the list box. The top row marks padnoir with ● and counts one change not saved. Save applies the new size to the running consoles at once. Until then the console still uses 10 pt.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 My-Look · [u] Try it now
   Used by        console
   Name           My-Look
   Font set       cullet-mono
   Text font      Cullet Mono
   Size           11 pt                                                                       ◂ ▸
   Color scheme   vga
   Effects        No filter
   ▸ More details
 Save gives the consoles a new size at once.
 ┌ drawn in the console's current font ───────────────────────────────────────────────────────────┐
 │user@desk:~/notes$ ls -l                                                                        │
 │drwxr-xr-x  2 user user 4096 Nov 10 09:12 drafts                                                │
 │-rw-r--r--  1 user user 1823 Nov 10 09:14 plan.txt                                              │
 │-rwxr-xr-x  1 user user  512 Nov  9 17:40 build.sh                                              │
 │user@desk:~/notes$ colors                                                                       │
 │red green yellow magenta cyan white                                                             │
 │grey red green yellow magenta cyan white                                                        │
 │Bold text and italic text beside plain text.                                                    │
 │┌──────────┬──────────┐                                                                         │
 ││ name     │ size     │                                                                         │
 │├──────────┼──────────┤                                                                         │
 ││ plan.txt │ 1.8 KiB  │                                                                         │
 │└──────────┴──────────┘                                                                         │
 │Accents: café, naïve, Ångström, Straße, žluťoučký                                               │
 └────────────────────────────────────────────────────────────────────────────────────────────────┘
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Choose  [e] Edit set  [Esc] Back  [A] Activate  [f] Fix  [Ctrl+S] Save  [.] More  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 8, `Size  11 pt  ◂ ▸`.*

Esc goes back to the list and keeps the change, and My-Look's line in the list reads `11 pt Cullet Mono`. In a terminal of 80×25, the top row gets tighter: the menus lose their ▾, the tabs sit closer, and the facts get shorter. The name goes first, so the row ends `1 not saved, 3 problems`. Each count opens what it counts: a click on "1 not saved" opens Show changes, and a click on "3 problems" the Problems screen.

```text
 File  Actions │ Fonts Effects Looks Flow Settings Help  1 not saved, 3 problems
────────────────────────────────────────────────────────────────────────────────
 Looks                          │ My-Look
   My-Look  this console · 1 f… │ Used by        console
     11 pt Cullet Mono          │ Font set       cullet-mono
   default             built in │ Text font      Cullet Mono
     automatic size, cullet-mo… │ Size           11 pt
   vt-console          built in │ Color scheme   vga
     automatic size, terminus,… │ Effects        No filter
   builtin             built in │ Fonts          ○ 1 font missing, 2 not active
     automatic size, vtium-bui… │                [Enter] says which and why
 ▾ Font sets and pointer themes │
 Font sets                      │ ┌ drawn in the console's current font ──────┐
   broken                       │ │user@desk:~/notes$ ls -l                   │
   cullet-mono   1 font missing │ │drwxr-xr-x  2 user user 4096 Nov 10 09:12 d│
   latin1                       │ │-rw-r--r--  1 user user 1823 Nov 10 09:14 p│
   minspec-16                   │ │-rwxr-xr-x  1 user user  512 Nov  9 17:40 b│
   proof                        │ │user@desk:~/notes$ colors                  │
   tiny5                        │ │red green yellow magenta cyan white        │
 Color schemes                  │ │grey red green yellow magenta cyan white   │
   legacy                       │ │Bold text and italic text beside plain text│
   vga                          │ └───────────────────────────────────────────┘
   nord                         │ Pictures need a terminal with kitty graphics.
────────────────────────────────────────────────────────────────────────────────
 [Enter] Open  [n] New look  [Ctrl+S] Save  [.] More       [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 4, `My-Look  this console · 1 f…`. Drawn at 80×25.*

## Undo and Redo

On the list, Alt+F opens File, and the menu names the change Undo would take back. Ctrl+Z works without the menu.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 3 problems
┌───────────────────────────────────┐───────────────────────────────────────────────────────────────
│ New…                              │
│ Open                            › │
├───────────────────────────────────┤
│ Undo: The look My-Look…  Ctrl+Z   │
│ Redo · nothing to redo   Ctrl+Y   │
├───────────────────────────────────┤
│ Save…                    Ctrl+S   │
│ Show changes                      │
│ Problems                  Alt+P   │
│ Edit as text…                     │
├───────────────────────────────────┤
│ Revert to saved…                  │
│ History                  Ctrl+R › │
├───────────────────────────────────┤
│ Quit                          q   │
└───────────────────────────────────┘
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
 [Esc] Close  [Enter] Pick                                                     [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. In the menu, bold and underlined, N of New…, O of Open, U of Undo, S of Save… and c of Show changes. Also P of Problems, E of Edit as text…, R of Revert to saved…, H of History and Q of Quit. Highlighted: the File menu, row 3, `New…`.*

Esc closes the menu, and Ctrl+Z takes the size back. The card beside the list shows 10 pt again, the top row loses its ●, and the message line says what Undo did.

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
 Font sets                        │ ┌ drawn in the console's current font ────────────────────────┐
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
   solarized-white                │ └─────────────────────────────────────────────────────────────┘
   soft-black                     │ Pictures need a terminal with kitty graphics.
 Undone: The look My-Look uses Cullet Mono at 11 pt. [Ctrl+Y] redoes it.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Open  [n] New look  [r] Remove  [c] Copy  [Ctrl+S] Save  [.] More     [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 4, `My-Look  this console · 1 fon…`.*

The File menu now offers "Redo: The look My-Look uses Cullet Mono at 11 pt.", and Ctrl+Y puts 11 pt back. The message line says "Redone: The look My-Look uses Cullet Mono at 11 pt. [Ctrl+Z] undoes it.", and the top row counts one change not saved again.

## Using the look on the console

The person wants to see the change on the console before saving it. With My-Look highlighted in the Looks list, `u` (Use) applies the look to this console at once: its font set at its size, 11 pt. Use goes ahead even where the console already draws the font set, at its size or another. Only a problem of the configuration stops it. My-Look still has 3 fonts that are not active, so the message line says "3 fonts of the look My-Look are not active. [f] Fix on the look's card activates them." Once the draft activates them, Use draws them before Save.

Once the console draws the look, the message row asks "Keep this look? [Enter] Keep  [Esc] Go back  (10 s)" and counts down. Esc, any other key or the end of the countdown puts the console back as it was, and nothing is written: the draft and vtium.conf stay as they were. Enter within the countdown makes My-Look the look of the console's terminal, as one change, and opens Save's review at once. One Save then makes the look saved and in use. Save writes the whole draft, so its review lists the change to 11 pt as well. If the person leaves Save, or the save fails, the console goes back and the change stays in the draft. [Chapter 3](03-saving.md) goes through Save.

The Fonts and Effects tabs preview a font or an effect and send nothing to the console. A font reaches the console only through a look that is used.

### When Use cannot run

Use needs a vtium console with `allow-font-ops` on, and padnoir's console is one. Elsewhere `u` says why it cannot run, in one line on the message row, and F1 opens the rest of the reason.

- In an ssh session from another machine, or any terminal that is not a vtium console, the line reads "Use requires a vtium console. This terminal is not one. [F1] Details"
- On a vtium console whose `allow-font-ops` is off, it reads "Use is off: allow-font-ops is off. Turn it on in Settings › Fonts and text."
- On a look whose font the console will not take, it reads "The console rejected DejaVuSansMono.ttf and kept cullet-mono. [F1] Details"

## Quitting

`q` asks first, because one change is not saved: "1 unsaved change. If you quit, the change stays in the draft.", with `[s] Save, then quit  [Esc] Cancel  [q] Quit` on the action bar. The person presses `q` again, and vtium-config quits. The draft already holds the change, and one line on the shell says that it waits:

`vtium-config: padnoir has 1 unsaved change. Run vtium config tui to reopen padnoir.`

Where it leaves you: vtium-config has quit, and padnoir holds one change not saved, `font-size = 11` in My-Look: `padnoir ● 1 not saved · 3 problems`. The console draws cullet-mono at 10 pt, and History is empty.
