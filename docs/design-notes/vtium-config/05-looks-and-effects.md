# Looks and effects

Where this chapter starts: the save of 2026-11-28 at 10:20 holds My-Look at 12 pt without root's `osd = full`, and the console draws 12 pt: `padnoir · 3 problems`. History lists two versions: root's file of 10:05, listed at 10:20, and the file of 2026-11-12 08:53, listed at 09:40.

A look puts together what the console draws with: a font set and its size, a color scheme, a vtlook that holds the frame's filters, and a pointer theme. The pieces are resources. A look can use a resource only while it is active: root trusts it, and the batch, the list of active resources, holds it. [ADR-1205](../../architecture/font/ADR-1205-a-look-is-assembled-from-the-active-resources-and-a-resource-can-be-activated-only-from-a-root-owned-folder-on-a-filesystem-that-stays-mounted.md) decides how a look is assembled. The person wants a second look for the evening, with darker colors.

## The Looks tab's lists

Alt+L opens the Looks tab. Its list holds the looks first: My-Look, which this console draws, then vtium's three built-in looks, default, vt-console and builtin. A line under each look gives its size and font. The font sets, the color schemes and the pointer themes wait in a closed section at the end, `▸ Font sets and pointer themes`, which opens when the highlight reaches it. The card beside the list shows the highlighted entry. My-Look's card counts 1 font missing and 2 not active, and says that Enter tells which and why. Enter opens the look's own card, whose `[f] Fix` plays the fix of the problem it shows. [Chapter 10](10-problems-and-fonts.md) uses it.

With a color scheme highlighted, the card shows where the scheme comes from, its state and the looks that use it. Below that come its 16 colors and a line of text in its own foreground and background. vga is built in, so it is always active.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Looks                            │ Color scheme vga
   default · built in             │
   vt-console · built in          │ File      built in
   builtin · built in             │ State     ● always active
   My-Look · 1 font missing, 2 n… │ Used by   My-Look
 Font sets                        │
   broken                         │
   cullet-mono · 1 font missing   │
   latin1                         │
   minspec-16                     │
   proof                          │ ┌ vga's colors ───────────────────────────────────────────────┐
   tiny5                          │ │  0 ██ #000000   1 ██ #aa0000   2 ██ #00aa00   3 ██ #aa5500  │
 Color schemes                    │ │  4 ██ #0000aa   5 ██ #aa00aa   6 ██ #00aaaa   7 ██ #aaaaaa  │
   legacy                         │ │  8 ██ #555555   9 ██ #ff5555  10 ██ #55ff55  11 ██ #ffff55  │
   vga                            │ │ 12 ██ #5555ff  13 ██ #ff55ff  14 ██ #55ffff  15 ██ #ffffff  │
   nord                           │ │                                                             │
   solarized                      │ │  ~/notes $ ls -l todo.txt error done                        │
   solarized-black                │ │                                                             │
   solarized-white                │ │                                                             │
   soft-black                     │ │                                                             │
   base16-dark                    │ │                                                             │
   base16-light                   │ │                                                             │
   paper                          │ │                                                             │
   dusk                           │ │                                                             │
   loose                          │ └─────────────────────────────────────────────────────────────┘
   broken                         │
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Open  [n] New  [c] Copy  [e] Edit  [Ctrl+S] Save  [.] More            [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 17, `vga`.*

The built-in schemes run from legacy to base16-light. paper ships with vtium in /usr/share/vtium/palettes, and dusk is the administrator's, in /etc/vtium/palettes. loose fails the trust rule, and broken does not read, so neither can be active. Enter on a scheme opens the same facts as a page of their own.

The pointer themes come last. A pointer theme's card shows its pointers at the console's pointer size, here 16 px. This terminal shows no pictures, so the box names the five shapes in words and says where the console shows each one. In a terminal that shows pictures, the font helper draws the theme's own pointers in the box. Adwaita is installed and trusted, and not active. Space activates it, with every file in its folder.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
   builtin · built in             │ Pointer theme Adwaita
   My-Look · 1 font missing, 2 n… │
 Font sets                        │ Folder    /usr/share/icons/Adwaita
   broken                         │           each file in the folder is active while the folder i…
   cullet-mono · 1 font missing   │ State     ○ not active · trusted
   latin1                         │ Used by   no look
   minspec-16                     │
   proof                          │
   tiny5                          │
 Color schemes                    │
   legacy                         │ ┌ its pointers at 16 px ──────────────────────────────────────┐
   vga                            │ │ arrow   the usual pointer                                   │
   nord                           │ │ text    over text you can select                            │
   solarized                      │ │ hand    over a link or a button                             │
   solarized-black                │ │ wait    while a program is busy                             │
   solarized-white                │ │ resize  over an edge you can drag sideways                  │
   soft-black                     │ │                                                             │
   base16-dark                    │ │                                                             │
   base16-light                   │ │                                                             │
   paper                          │ │                                                             │
   dusk                           │ │                                                             │
   loose                          │ │                                                             │
   broken                         │ │                                                             │
 Pointer themes                   │ │                                                             │
   vtium's own pictures           │ └─────────────────────────────────────────────────────────────┘
   Adwaita                        │ This terminal shows no pictures, so the box names the theme's …
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Space] Activate  [Enter] Open  [Ctrl+F] Search  [Ctrl+S] Save  [F1] Help     [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 28, `Adwaita`.*

Below Adwaita is stray, which can never be active. Its card says why: "/usr/share/icons/stray/cursors/left_ptr: this symbolic link leaves the theme's folder." Under that, it says "vtium treats a theme that fails the trust rule as missing."

## Color schemes of your own

The person wants nord a little darker for the evening. A color scheme of the person's own lives in /etc/vtium/palettes, and the Looks tab makes one in four ways:

- `[n] New` makes a scheme from legacy's colors, named new-scheme until the person types a name.
- `[c] Copy` makes a scheme from the highlighted one's colors.
- `[F2] Rename` gives a scheme a new name, and the looks that name it follow.
- `[r] Remove` takes a scheme away, and asks first.

Rename and Remove sit behind `[.] More`, with `[e] Edit`. Each act is one change, which Undo takes back and Save makes real. The person highlights nord and presses `c`. The form offers the name nord-copy, and the person makes it nord-dark.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
   builtin · built in             │ Copy of nord
   My-Look · 1 font missing, 2 n… │
 Font sets                        │ Name         nord-dark
   broken                         │ Colors from  nord
   cullet-mono · 1 font missing   │
   latin1                         │
   minspec-16                     │ [Enter] keeps it, as one change. [Esc] cancels.
   proof                          │
   tiny5                          │
 Color schemes                    │
   legacy                         │ ┌ nord's colors ──────────────────────────────────────────────┐
   vga                            │ │  0 ██ #3b4252   1 ██ #bf616a   2 ██ #a3be8c   3 ██ #ebcb8b  │
   nord                           │ │  4 ██ #81a1c1   5 ██ #b48ead   6 ██ #88c0d0   7 ██ #e5e9f0  │
   solarized                      │ │  8 ██ #4c566a   9 ██ #bf616a  10 ██ #a3be8c  11 ██ #ebcb8b  │
   solarized-black                │ │ 12 ██ #81a1c1  13 ██ #b48ead  14 ██ #8fbcbb  15 ██ #eceff4  │
   solarized-white                │ │                                                             │
   soft-black                     │ │  ~/notes $ ls -l todo.txt error done                        │
   base16-dark                    │ │                                                             │
   base16-light                   │ │                                                             │
   paper                          │ │                                                             │
   dusk                           │ │                                                             │
   loose                          │ │                                                             │
   broken                         │ │                                                             │
 Pointer themes                   │ │                                                             │
   vtium's own pictures           │ └─────────────────────────────────────────────────────────────┘
   Adwaita                        │
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Cancel  [Enter] Keep  [Backspace] Delete                                       [Ctrl+C] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 15, `nord`, row 5, `Name  nord-dark`.*

Enter keeps the copy. The list adds `nord-dark · new, not saved`, and the card gives the file that Save writes. vtium draws a scheme's file only while the batch holds it, so the copy is active from the start. The top row counts one change.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
   builtin · built in             │ Color scheme nord-dark
   My-Look · 1 font missing, 2 n… │
 Font sets                        │ new, not saved
   broken                         │ File      /etc/vtium/palettes/nord-dark.palette
   cullet-mono · 1 font missing   │ State     ● active
   latin1                         │ Used by   no look
   minspec-16                     │
   proof                          │
   tiny5                          │
 Color schemes                    │
   legacy                         │ ┌ nord-dark's colors ─────────────────────────────────────────┐
   vga                            │ │  0 ██ #3b4252   1 ██ #bf616a   2 ██ #a3be8c   3 ██ #ebcb8b  │
   nord                           │ │  4 ██ #81a1c1   5 ██ #b48ead   6 ██ #88c0d0   7 ██ #e5e9f0  │
   solarized                      │ │  8 ██ #4c566a   9 ██ #bf616a  10 ██ #a3be8c  11 ██ #ebcb8b  │
   solarized-black                │ │ 12 ██ #81a1c1  13 ██ #b48ead  14 ██ #8fbcbb  15 ██ #eceff4  │
   solarized-white                │ │                                                             │
   soft-black                     │ │  ~/notes $ ls -l todo.txt error done                        │
   base16-dark                    │ │                                                             │
   base16-light                   │ │                                                             │
   paper                          │ │                                                             │
   dusk                           │ │                                                             │
   loose                          │ │                                                             │
   broken                         │ │                                                             │
   nord-dark · new, not saved     │ │                                                             │
 Pointer themes                   │ └─────────────────────────────────────────────────────────────┘
   vtium's own pictures           │
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Space] Activate  [Enter] Open  [n] New  [c] Copy  [Ctrl+S] Save  [.] More    [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 26, `nord-dark · new, not saved`.*

`e` opens the editor. A built-in or shipped scheme is copied before it is edited, so `e` on nord would have made the copy too. The editor lists the 16 colors in two columns, then the foreground beside the background and the cursor beside the selection, each with its swatch and its value. The arrows move between the colors. Enter opens the highlighted color's list box: Type a color first, then the scheme's own 16 colors by name, and for the cursor and the selection, Not set. `#` types the color as `#` and six hex digits. Each color kept is one change, which Ctrl+Z takes back.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help           workstation ● 1 not saved
────────────────────────────────────────────────────────────────────────────────────────────────────
 Color scheme dusk › Edit

  The 16 colors
   0 black          ██ #182028      8 bright black   ██ #788088
   1 red            ██ #dc5028      9 bright red     ██ #848c94
   2 green          ██ #303840     10 bright green   ██ #9098a0
   3 yellow         ██ #3c444c     11 bright yellow  ██ #9ca4ac
   4 blue           ██ #485058     12 bright blue    ██ #a8b0b8
   5 magenta        ██ #545c64     13 bright magenta ██ #b4bcc4
   6 cyan           ██ #606870     14 bright cyan    ██ #c0c8d0
   7 white          ██ #6c747c     15 bright white   ██ #ccd4dc

  Foreground        ██ #d8d8d8     Background        ██ #181818
  Cursor            not set        Selection         not set












────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Change  [#] Type hex  [Esc] Back  [Ctrl+Z] Undo  [Ctrl+Y] Redo  [.] More          [q] Quit
```

*This block is the Looks tab's screen baseline `looks-scheme-edit`, drawn on the screen map's machine with its own scheme dusk, so its names differ from the person's. Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, and color 0, black.*

The person leaves nord-dark's colors as they are for now, and Esc goes back to the list. F2 renames it nord-night, with the same form as the copy. The form's "Follows it" line names the looks that follow the new name, and here it reads "no look". Then `r` asks "Remove the scheme nord-night? No look uses the scheme." The person answers `y`. The scheme was only in the document, so removing it takes the copy back whole, and the top row counts no change.

## Two questions on the way

`w` in Looks lets programs resize the grid, which changes a setting, so it asks first. The question takes the line above the action bar, and the bar holds the answers. The person presses Esc, and nothing changes.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
   builtin · built in             │ My-Look                The display group console uses this look
   My-Look · 1 font missing, 2 n… │
 Font sets                        │ Font set       cullet-mono
   broken                         │ Size           12 pt
   cullet-mono · 1 font missing   │ Color scheme   vga
   latin1                         │ vtlook         No filter
   minspec-16                     │ Pointer theme  vtium's own pictures, from vtium.conf
   proof                          │ Smallest cell  any
   tiny5                          │ Fonts          ○ 1 font missing, 2 not active
 Color schemes                    │                [Enter] says which and why
   legacy                         │ ┌ drawn in the console's current font ────────────────────────┐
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
   vtium's own pictures           │ Pictures need a terminal with kitty graphics.
 Turn on Text area size set by programs? This sets allow-window-ops = on, so a program can set the …
────────────────────────────────────────────────────────────────────────────────────────────────────
 [y] Yes  [Esc] Cancel
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 4, `My-Look · 1 font missing, 2 n…`.*

`r` on a look deletes it, so it asks first too: "Delete the look My-Look? The display group console then uses the default look." The person presses Esc again.

## Removing a font set

The font set broken does not read: its card says "Not readable: broken.vtfrit:2: antialias= takes auto or no". No look uses it. `r` on it marks it for removal at the next save, without a question, as the screen shows, and `r` again takes the mark back. The mark is one change. The person leaves broken in place for now.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Looks                            │ Font set broken                                 used by no look
   default · built in             │
   vt-console · built in          │ removed at the next save
   builtin · built in             │ No font set of this name is installed or added.
   My-Look · 1 font missing, 2 n… │
 Font sets                        │ Fonts by role
   broken · removed at the next … │   vtium-config does not check these fonts. No look uses this f…
   cullet-mono · 1 font missing   │
   latin1                         │
   minspec-16                     │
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
 Font set broken is removed at the next save. [r] again takes the mark back.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Open  [n] New  [r] Remove  [e] Edit  [Ctrl+S] Save  [.] More          [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 9, `broken · removed at the next …`.*

## A new look

`n` among the looks makes a look and opens its card with the name being typed. The person replaces new-look with Evening. The top row counts the steps since the last save, so it shows 1 not saved while the name is typed: the new look. Enter keeps the name, which is the second step. Each choice starts as what vtium.conf gives a look that sets nothing: no font, the automatic size, and legacy's colors. `c` (Copy) would instead start from the highlighted look, a built-in one included, with every key that look sets.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 new-look · [u] Try it now
   Used by        no display group  [Enter] Make it the console's look
   Name           Evening
   Font           same as every look: none
   Size           same as every look: automatic
   Color scheme   same as every look: legacy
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
 │user@desk:~/notes$                                                                              │
 └────────────────────────────────────────────────────────────────────────────────────────────────┘
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Cancel  [Enter] Keep  [Backspace] Delete                                       [Ctrl+C] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 5, `Name  Evening`.*

Enter on Font opens the font picker over the installed families, and the person picks DejaVu Sans Mono. vtium-config makes a font set from the family for the look, dejavu-sans-mono, which Save writes with the look. The person leaves the size automatic. Enter on Color scheme opens the schemes, and the person picks nord.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 3 not saved · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Evening · [u] Try it now
   Used by        no display group  [Enter] Make it the console's look
   Name           Evening
   Font           DejaVu Sans Mono
   Size           same as every look: automatic
   Color scheme   same as every look: legacy
                 ┌──────────────────────────────┐
                 │ ● same as every look: legacy │
                 │ ○ legacy                     │
                 │ ○ vga                        │
                 │ ○ nord                       │
                 │ ○ solarized                  │
                 │ ○ solarized-black            │
                 │ ○ solarized-white            │
                 │ ○ soft-black                 │
                 │ ○ base16-dark                │
                 │ ○ base16-light               │
                 │ ○ custom                     │
                 │ ○ paper                      │
                 │ ○ dusk                       │
                 └──────────────────────────────┘
 ││ plan.txt │ 1.8 KiB  │                                                                         │
 │└──────────┴──────────┘                                                                         │
 │Accents: café, naïve, Ångström, Straße, žluťoučký                                               │
 │user@desk:~/notes$                                                                              │
 └────────────────────────────────────────────────────────────────────────────────────────────────┘
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Pick  [Esc] Back  [Ctrl+F] Search  [Ctrl+Z] Undo  [F1] Help  [Ctrl+S] Save        [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 8, `Color scheme  same as every look: legacy`, row 13, `○ nord`.*

The Effects line lists the vtlooks, and the box marks the one that does not read. The person picks sepia, the administrator's vtlook, for the third choice. The Pointer theme line, under More details, lists only the active themes, so Adwaita is not in it, and the person leaves it at vtium's own pictures.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 4 not saved · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Evening · [u] Try it now
   Used by        no display group  [Enter] Make it the console's look
   Name           Evening
   Font           DejaVu Sans Mono
   Size           same as every look: automatic
   Color scheme   nord
   Effects        No filter
                 ┌────────────────────────┐
                 │ ● No filter            │
                 │ ○ amber                │
                 │ ○ crt                  │
                 │ ○ green, does not read │
                 │ ○ sepia                │
                 └────────────────────────┘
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
 │user@desk:~/notes$                                                                              │
 └────────────────────────────────────────────────────────────────────────────────────────────────┘
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Pick  [Esc] Back  [Ctrl+F] Search  [Ctrl+Z] Undo  [F1] Help  [Ctrl+S] Save        [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 9, `Effects  No filter`, row 15, `○ sepia`.*

Each choice adds a line to the look, so the top row counts 5 not saved. Esc leaves the card and keeps its changes, and the list now holds Evening below My-Look, above the three built-in looks. Its line reads `automatic size, DejaVu Sans…`, and the message row says that the font set dejavu-sans-mono is unsaved. The Flow tab gives a look to a terminal, and Evening has none yet. [Chapter 6](06-flow.md) wires the terminals.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 5 not saved · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Looks                            │ Evening
   My-Look  this console · 1 fon… │ Used by        no display group
     12 pt Cullet Mono            │ Font           DejaVu Sans Mono
   Evening                        │ Size           same as every look: automatic
     automatic size, DejaVu Sans… │ Color scheme   nord
   default               built in │ Effects        sepia
     automatic size, cullet-mono… │
   vt-console            built in │
     automatic size, terminus, b… │
   builtin               built in │
     automatic size, vtium-built… │ ┌ drawn in the console's current font ────────────────────────┐
 ▸ Font sets and pointer themes   │ │user@desk:~/notes$ ls -l                                     │
                                  │ │drwxr-xr-x  2 user user 4096 Nov 10 09:12 drafts             │
                                  │ │-rw-r--r--  1 user user 1823 Nov 10 09:14 plan.txt           │
                                  │ │-rwxr-xr-x  1 user user  512 Nov  9 17:40 build.sh           │
                                  │ │user@desk:~/notes$ colors                                    │
                                  │ │red green yellow magenta cyan white                          │
                                  │ │grey red green yellow magenta cyan white                     │
                                  │ │Bold text and italic text beside plain text.                 │
                                  │ │┌──────────┬──────────┐                                      │
                                  │ ││ name     │ size     │                                      │
                                  │ │├──────────┼──────────┤                                      │
                                  │ ││ plan.txt │ 1.8 KiB  │                                      │
                                  │ │└──────────┴──────────┘                                      │
                                  │ └─────────────────────────────────────────────────────────────┘
                                  │ Font set dejavu-sans-mono is unsaved. Press [Ctrl+S] to save a…
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Open  [n] New look  [r] Remove  [c] Copy  [Ctrl+S] Save  [.] More     [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 6, `Evening`.*

## A new font set

The Looks tab also makes font sets: `n` among the font sets opens the form. A font set names a font for each role, and vtium tries the roles in row order, so each later font supplies what the ones before it lack. `[F1] About font sets` explains font sets and each role.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 6 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 New font set

   Text font          none
   Box drawing        vtium's own lines, unless the text font has them all
   Scripts            none
   Symbols and icons  none
   Emoji              none
   Fallback           none
   Name               new-font-set
   Add this font set

 vtium tries the fonts in row order; each one supplies what those above lack.














────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Back  [Enter] Choose  [Ctrl+Z] Undo  [F1] About font sets  [Ctrl+F] Find            [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 5, `Text font  none`.*

Enter on a role opens Other… first, then the active fonts that can fill it, the font built into vtium among them.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 6 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 New font set

   Text font          none
   Box drawing       ┌─────────────────────────────────────────────────────────────┐
   Scripts           │ ○ Other…                                                    │
   Symbols and icons │ ○ DejaVu Sans Mono  /usr/share/fonts/TTF/DejaVuSansMono.ttf │
   Emoji             │ ○ Cullet Mono       /usr/share/vtium/fonts/cullet-mono.otf  │
   Fallback          │ ○ vtium-builtin     built in                                │
   Name              └─────────────────────────────────────────────────────────────┘
   Add this font set

 vtium tries the fonts in row order; each one supplies what those above lack.














────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Pick  [Esc] Back  [Ctrl+F] Search  [Ctrl+Z] Undo  [F1] Help                       [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 5, `Text font  none`.*

The name is new-font-set, or new-font-set-2 and on when another font set has that name, until the person types another. The first character typed replaces it whole. The person only wanted to see the form, so Esc twice leaves it, and no font set is made. On an existing font set, `e` opens this form filled in with the set's roles, and the Fonts tab's `a` opens it at a role with a font already chosen.

## Effects

Alt+E opens Effects. A vtlook chooses filters in two layers. The color layer is built into vtium: gamma, contrast, tint, color-blind, cube, which reads a `.cube` color table, and levels. Both drawing paths draw it. The spatial layer is shader files, and vtium ships five: scanlines, sharpen, mask, curvature and glow. The GPU path draws every spatial filter. The CPU path draws only the package's scanlines and mask, which read nothing but the pixel they write. [ADR-1304](../../architecture/render/ADR-1304-vtium-s-frame-filters-are-built-in-and-a-vtlook-file-chooses-them-and-sets-their-parameters.md) decides both layers.

The list has four groups: the vtlooks, the color maps, the shaders and the filters. Each filter's row says which paths draw it. Enter on "Show: All ▾" shows one group or all of them. padnoir has the five shaders active, and the box beside the list says that this terminal shows no pictures.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 5 not saved · 3 problems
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
  loose.cube not active · trust │ This terminal cannot display images, so effects cannot be
  mine.cube  your own           │ previewed here.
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
 [Enter] Open  [Ctrl+F] Search  [Ctrl+S] Save  [Ctrl+Z] Undo  [F1] Help        [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Effects tab.*

Enter on a vtlook opens its detail: its file, whether it reads, its filters in order with their settings, and the color maps it names. The detail does not show the requirements or which displays meet them yet. sepia, the vtlook that Evening uses, reads the color map sepia.cube.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 5 not saved · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 vtlook sepia · administrator's · used by Evening

   File      /etc/vtium/looks/sepia.vtlook
   Reads     without errors

 Spatial layer   none
 Color layer, in order
   1  cube       file sepia.cube

 Color maps used by this vtlook
   /etc/vtium/looks/sepia.cube   ● active

 Requires   in the file's [requires] section, not shown here yet
 Displays   not shown here yet












────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Back  [Ctrl+Z] Undo  [F1] Help  [Ctrl+F] Find  [Ctrl+S] Save                        [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Effects tab.*

The administrator's green vtlook hides the preset of the same name, and it does not read. Its detail gives the error whole: "/etc/vtium/looks/green.vtlook:2: color filter 1 of 1, glow: checking: found glow, needs gamma, contrast, tint, color-blind, cube or levels". It adds that "A display group that names this vtlook draws the built-in vtlook instead. vtium's log says where the error is."

Enter on scanlines shows its layer, what it does, which paths draw it, its shader file, and its settings with their defaults. The crt preset is the one vtlook that names it here. vtium also declares a filter named crt, which has no shader file, so its row says `no file`. A vtlook can name it, and vtium checks its settings and leaves it out of the picture.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 5 not saved · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Filter scanlines · spatial filter · CPU+GPU · in vtlooks crt

   Layer     spatial: runs before the turn. CPU path: only scanlines and mask.
   Does      Darkens the last row of every period rows of the picture.
   State     drawn on the CPU path and the GPU path
   File      /usr/share/vtium/shaders/scanlines.vtshader

 Settings, with their defaults
   period     3        integer, 2 to 8: Rows from one dark line to the next.
   strength   0.3      number, 0 to 1: How much each line darkens: 0 leaves it, 1 makes it black.

 vtlooks that name this filter
   crt













────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Back  [Ctrl+Z] Undo  [F1] Help  [Ctrl+F] Find  [Ctrl+S] Save                        [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Effects tab.*

A filter needs no activating, and Space on one says so: "You do not activate a filter. A vtlook names each filter in a section." A color map does need it. Space on a color map that a look uses asks first and names that look, and the person presses Esc.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 5 not saved · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Show: All ▾         2–20 of 27 │ Color map sepia.cube
                                │
  amber      preset             │ file     /etc/vtium/looks/sepia.cube
  crt        preset             │ state    ● active · trusted
  green      preset, hidden     │ used by  Evening, through the vtlook sepia
  green      admin's, error     │
  sepia      admin's            │ ┌ sepia.cube, on the sample screen ─────────────────────────────┐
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
  sharpen.vts… ● active         │ └───────────────────────────────────────────────────────────────┘
 Filters                        │ This terminal cannot display images, so effects cannot be
  gamma       color: CPU+GPU    │ previewed here.
  contrast    color: CPU+GPU    │
  tint        color: CPU+GPU    │
  color-blind color: CPU+GPU    │
  cube        color: CPU+GPU    │
 Deactivate the color map sepia.cube? Evening uses the color map through the vtlook sepia. After you
 save, these looks draw with no filter.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [y] Yes  [Esc] Cancel
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Effects tab, row 11, `sepia.cube ● active`.*

## Planned: editing vtlooks and the shader filters

The Effects tab reads vtlooks and shaders and does not yet make or change them. A shader's detail already comes from the `#pragma vtium` header of its file: its help line, its license, and each parameter's kind, range and default. [ADR-1304](../../architecture/render/ADR-1304-vtium-s-frame-filters-are-built-in-and-a-vtlook-file-chooses-them-and-sets-their-parameters.md) plans the rest, and the TUI cannot draw those screens yet:

- An animated shader is marked so in the Shaders group (slice 11), and a shader's detail adds its measured cost against the frame-rate floor (D15, D16).
- A shader in Ghostty's dialect loads as its author wrote it, and a translation report lists what vtium does not support (D20).
- `n` among the vtlooks makes one from the default template or as a copy of another. Editing a vtlook shows its two layers in order, adds filters from their declarations, and sets each value with a control that fits its kind. Alt+↑ and Alt+↓ move a filter within its layer (D1, D11, slice 7).
- The Requires line shows each requirement key, and the Displays line says whether each display meets them. A display that misses one draws the built-in vtlook (D6, D7).
- At a vtium console, `p` previews a vtlook on the console. The preview is never a change (D11, D16).
- Removing a vtlook keeps a `.bak` copy, and Remove refuses a preset and a vtlook that a look names (D11).

## Saving the evening look

The person presses Ctrl+S. Save's review says in words what saving changes: Evening uses DejaVu Sans Mono, sets its vtlook to sepia, and uses the color scheme nord. A line under them counts the one font set that the save writes. The check's three warnings stay, since none of them stops a save. [Chapter 3](03-saving.md) walks through the review.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 5 not saved · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
┌ Save to /etc/vtium/vtium.conf ──────────────────────────────────────────────────────────────── × ┐
│  What saving changes:                                                                            │
│    The look Evening uses DejaVu Sans Mono.                                                       │
│    The look Evening sets vtlook to sepia.                                                        │
│    The look Evening uses the color scheme nord.                                                  │
│    1 font set                                                                                    │
│                                                                                                  │
│  A font required by a font set is missing:                                                       │
│    Symbols Nerd Font Mono, in the font set cullet-mono                                           │
│  [Enter] Save anyway · [f] Go to the font set · [Esc] Cancel                                     │
│  If you save anyway, vtium draws the text from the set's other fonts.                            │
│                                                                                                  │
│  2 warnings: you can save with them, or fix them first.                                          │
│    Fonts       A font that the configuration uses is not active.                                 │
│    Fonts       You cannot activate NotoColorEmoji.ttf. The font fails the trust rule.            │
│  [Esc] goes back, and [Alt+P] there lists the problems to fix.                                   │
│                                                                                                  │
│  vtium on each VT reloads the new vtium.conf and font sets.                                      │
│  Before the install, vtium-config offers a restart where a change needs one.                     │
│  Save runs sudo vtium-config apply, and sudo asks for your password once.                        │
│                                                                                                  │
│                                                                                                  │
│                                                                                                  │
│                                                                                                  │
│                                                                                                  │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Ctrl+S] Save  [w] Whole file  [Esc] Cancel  [f] Go to the font set  [F1] Help  [.] More  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Effects tab.*

Ctrl+S again saves through sudo, as in [chapter 3](03-saving.md). A new look, a new font set and a color scheme all take effect when vtium reloads, so Save asks nothing about a restart. The save has nothing more to say, so Save closes its review and goes back to the Effects tab, where the line above the bar starts "Saved /etc/vtium/vtium.conf: 5 changes." History keeps each version with the time a save replaced it. So the file of 10:20 shows in History at 11:00.

Where it leaves you: the save of 2026-11-28 at 11:00 holds the look Evening, with DejaVu Sans Mono in the new font set dejavu-sans-mono, nord and the vtlook sepia: `padnoir · 3 problems`. No terminal uses Evening yet. History lists three versions, listed at 11:00, 10:20 and 09:40 on 2026-11-28.
