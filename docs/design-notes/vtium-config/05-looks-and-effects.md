# Looks and effects

Where this chapter starts: the save of 2026-11-28 at 10:20 holds My-Look at 12 pt without root's `osd = full`, and the console draws 12 pt: `padnoir · 3 problems`. History lists two versions: root's file of 10:05, listed at 10:20, and the file of 2026-11-12 08:53, listed at 09:40.

A look puts together what the console draws with: a font set and its size, a color scheme, a vtlook that holds the frame's filters, and a pointer theme. The pieces are resources. A look can use a resource only while it is active: root trusts it, and the batch, the list of active resources, holds it. [ADR-1205](https://github.com/vtium/vtium/blob/main/docs/architecture/font/ADR-1205-a-look-is-assembled-from-the-active-resources-and-a-resource-can-be-activated-only-from-a-root-owned-folder-on-a-filesystem-that-stays-mounted.md) decides how a look is assembled. The person wants a second look for the evening, with darker colors.

## The Looks tab's lists

Alt+L opens the Looks tab. Its list holds the looks first: My-Look, which this console draws, then vtium's three built-in looks, default, vt-console and builtin. A line under each look gives its size and font. The font sets, color schemes, and pointer themes follow in a section that starts open. The card beside the list shows the highlighted entry. My-Look's card counts 1 font missing and 2 not active, and says that Enter tells which and why. Enter opens the look's own card, whose `[f] Fix` plays the fix of the problem it shows. [Chapter 10](10-problems-and-fonts.md) uses it.

A color scheme's card shows where the scheme comes from, whether it is active, and which looks use it. Below the 16 colors, a sample uses the scheme's foreground and background. The built-in schemes, including vga, are always active.

The file's location identifies who supplies the scheme. For example, paper ships with vtium in `/usr/share/vtium/palettes`, and the administrator keeps dusk in `/etc/vtium/palettes`. vtium cannot use loose because it fails the trust rule, or broken because it cannot read the file.

Pointer themes come last. The card previews the pointers at the console's pointer size, here 16 px. On a terminal that cannot display images, the card describes the five shapes and where each appears. For example, the hand marks a link or a button.

On Adwaita, Space would activate every file in the theme's folder. The next theme, stray, fails the trust rule because one of its symbolic links points outside the folder.

## Color schemes of your own

The person wants nord a little darker for the evening. A color scheme of the person's own lives in /etc/vtium/palettes, and the Looks tab makes one in four ways:

- `[n] New` makes a scheme from legacy's colors, named new-scheme until the person types a name.
- `[c] Copy` makes a scheme from the highlighted one's colors.
- `[F2] Rename` gives a scheme a new name, and the looks that name it follow.
- `[r] Remove` takes a scheme away, and asks first.

The person highlights nord and presses `c`. The form shows the original colors and suggests a name for the copy.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Looks                            │ Copy of nord
   My-Look  this console · 1 fon… │
     12 pt Cullet Mono            │ Name         nord-copy
   default               built in │ Colors from  nord
     automatic size, cullet-mono… │
   vt-console            built in │
     automatic size, terminus, b… │ [Enter] keeps the name as one change. [Esc] cancels.
   builtin               built in │
     automatic size, vtium-built… │
 ▾ Font sets and pointer themes   │
 Font sets                        │ ┌ nord's colors ──────────────────────────────────────────────┐
   broken                         │ │  0 ██ #3b4252  1 ██ #bf616a  2 ██ #a3be8c  3 ██ #ebcb8b     │
   cullet-mono     1 font missing │ │  4 ██ #81a1c1  5 ██ #b48ead  6 ██ #88c0d0  7 ██ #e5e9f0     │
   latin1                         │ │  8 ██ #4c566a  9 ██ #bf616a 10 ██ #a3be8c 11 ██ #ebcb8b     │
   minspec-16                     │ │ 12 ██ #81a1c1 13 ██ #b48ead 14 ██ #8fbcbb 15 ██ #eceff4     │
   proof                          │ │                                                             │
   tiny5                          │ │  ~/notes  todo.txt   Open folder                            │
 Color schemes                    │ │  Copying   ████████████░░░░  75%                            │
   legacy                         │ │   ✓ plan.txt       complete                                 │
   vga                            │ │   ! draft.md       newer copy                               │
   nord                           │ │   × budget.csv     access denied                            │
   solarized                      │ │     Retry   Skip    View log                                │
   solarized-black                │ │ ────────────────────────────────────                        │
   solarized-white                │ └─────────────────────────────────────────────────────────────┘
   soft-black                     │
 Type a name for the copy of nord, then press [Enter].
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Cancel  [Enter] Keep  [Backspace] Delete  [Ctrl+S] Save                        [Ctrl+C] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 23, `nord`, and row 5, `Name  nord-copy`.*

The person types `nord-dark` and presses Enter. The draft activates the new scheme so a look can use it. The card shows the file that Save writes, `/etc/vtium/palettes/nord-dark.palette`. Ctrl+Z undoes the copy and its activation together.

`e` opens the editor. A built-in or shipped scheme is copied before it is edited, so `e` on nord would have made the copy too. The editor lists the 16 colors in two columns, then the foreground beside the background and the cursor beside the selection, each with its swatch and its value. The arrows move between the colors. Enter opens the highlighted color's list box: Type a color first, then the scheme's own 16 colors by name, and for the cursor and the selection, Not set. `#` types the color as `#` and six hex digits. Each color kept is one change, which Ctrl+Z takes back.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Color scheme nord-dark › Edit · new, not saved

  The 16 colors
   0 black          ██ #3b4252      8 bright black   ██ #4c566a
   1 red            ██ #bf616a      9 bright red     ██ #bf616a
   2 green          ██ #a3be8c     10 bright green   ██ #a3be8c
   3 yellow         ██ #ebcb8b     11 bright yellow  ██ #ebcb8b
   4 blue           ██ #81a1c1     12 bright blue    ██ #81a1c1
   5 magenta        ██ #b48ead     13 bright magenta ██ #b48ead
   6 cyan           ██ #88c0d0     14 bright cyan    ██ #8fbcbb
   7 white          ██ #e5e9f0     15 bright white   ██ #eceff4

  Foreground        ██ #d8dee9     Background        ██ #2e3440
  Cursor            not set        Selection         not set












────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Change  [#] Type hex  [Esc] Back  [Ctrl+Z] Undo  [Ctrl+S] Save  [.] More          [q] Quit
```

*Marks: The Looks tab and color 0, black, are highlighted.*

The person leaves nord-dark's colors as they are for now, and Esc goes back to the list. F2 renames it nord-night, with the same form as the copy. The Used by line reads “no look”, so renaming the scheme changes no look. Then `r` asks "Remove the scheme nord-night? No look uses the scheme." The person answers `y`. The scheme was only in the document, so removing it takes the copy back whole, and the top row counts no change.

## Two questions on the way

The person highlights My-Look and presses `w`. vtium-config asks whether to let programs set the console's rows and columns. The question explains that vtium resizes the font to match. Esc cancels.

`r` on a look deletes it, so it asks first too: "Delete the look My-Look? The display group console then uses the default look." The person presses Esc again.

## Removing a font set

The card for the font set broken points to line 2 of `broken.vtfrit`, where `antialias=` needs `auto` or `no`. No look uses this font set. Pressing `r` marks it for removal and shows “Save removes the font set broken. [r] again cancels the removal.” The person presses `r` again to leave the file in place.

## A new look

`n` among the looks makes a look and opens its card with the name being typed. The person replaces new-look with Evening. The top row counts the steps since the last save, so it shows 1 not saved while the name is typed: the new look. Enter keeps the name, which is the second step. Each choice starts as what vtium.conf gives a look that sets nothing: no font, the automatic size, and legacy's colors. `c` (Copy) would instead start from the highlighted look, a built-in one included, with every key that look sets.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 new-look · [u] Try it now
   Used by        no display group  [Enter] Make it the console's look
   Name           Evening
   Font set       built in
   Text font      cullet-mono, then terminus, built in
   Size           same as every look: automatic
   Color scheme   same as every look: legacy
   Effects        No filter
   ▸ More details
 Save gives the consoles a new size at once.
 ┌ Current VT font ───────────────────────────────────────────────────────────────────────────────┐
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
 [Esc] Cancel  [Enter] Keep  [Backspace] Delete                                       [Ctrl+C] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 5, `Name  Evening`.*

The person chooses Text font and picks DejaVu Sans Mono from the active families. No existing set matches, so vtium-config creates `dejavu-sans-mono` and shows that name on the Font set line. The person leaves the size automatic and picks nord under Color scheme.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 3 not saved · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Evening · [u] Try it now
   Used by        no display group  [Enter] Make it the console's look
   Name           Evening
   Font set       dejavu-sans-mono
   Text font      DejaVu Sans Mono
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
 └────────────────────────────────────────────────────────────────────────────────────────────────┘
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Pick  [Esc] Back  [Ctrl+F] Search  [Ctrl+Z] Undo  [F1] Help  [Ctrl+S] Save        [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 9, `Color scheme  same as every look: legacy`, row 14, `○ nord`.*

The Effects line lists the vtlooks, and the box marks the one that does not read. The person picks sepia, the administrator's vtlook, for the third choice. The Pointer theme line, under More details, lists only the active themes, so Adwaita is not in it, and the person leaves it at vtium's own pictures.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 4 not saved · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Evening · [u] Try it now
   Used by        no display group  [Enter] Make it the console's look
   Name           Evening
   Font set       dejavu-sans-mono
   Text font      DejaVu Sans Mono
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
 └────────────────────────────────────────────────────────────────────────────────────────────────┘
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Pick  [Esc] Back  [Ctrl+F] Search  [Ctrl+Z] Undo  [F1] Help  [Ctrl+S] Save        [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 10, `Effects  No filter`, row 16, `○ sepia`.*

The top row now counts five changes. Esc returns to the list, where Evening appears below My-Look. The preview names both the set `dejavu-sans-mono` and its text font, DejaVu Sans Mono. The list marks the set `new, not saved`. No terminal uses Evening yet. [Chapter 6](06-flow.md) gives looks to terminals.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 5 not saved · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Looks                            │ Evening
   My-Look  this console · 1 fon… │ Used by        no display group
     12 pt Cullet Mono            │ Font set       dejavu-sans-mono
   Evening                        │ Text font      DejaVu Sans Mono
     automatic size, DejaVu Sans… │ Size           same as every look: automatic
   default               built in │ Color scheme   nord
     automatic size, cullet-mono… │ Effects        sepia
   vt-console            built in │
     automatic size, terminus, b… │
   builtin               built in │
     automatic size, vtium-built… │ ┌ 1/4 Shell · Current VT font [s] Next ───────────────────────┐
 ▾ Font sets and pointer themes   │ │user@desk:~/notes$ ls -l                                     │
 Font sets                        │ │drwxr-xr-x  2 user user 4096 Nov 10 09:12 drafts             │
   broken                         │ │-rw-r--r--  1 user user 1823 Nov 10 09:14 plan.txt           │
   cullet-mono     1 font missing │ │-rwxr-xr-x  1 user user  512 Nov  9 17:40 build.sh           │
   dejavu-sans-m…  new, not saved │ │user@desk:~/notes$ colors                                    │
   latin1                         │ │red green yellow magenta cyan white                          │
   minspec-16                     │ │grey red green yellow magenta cyan white                     │
   proof                          │ │Bold text and italic text beside plain text.                 │
   tiny5                          │ │┌──────────┬──────────┐                                      │
 Color schemes                    │ ││ name     │ size     │                                      │
   legacy                         │ │├──────────┼──────────┤                                      │
   vga                            │ ││ plan.txt │ 1.8 KiB  │                                      │
   nord                           │ │└──────────┴──────────┘                                      │
   solarized                      │ └─────────────────────────────────────────────────────────────┘
   solarized-black                │ Font set dejavu-sans-mono is unsaved. Press [Ctrl+S] to save a…
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Open  [n] New look  [r] Remove  [c] Copy  [Ctrl+S] Save  [.] More     [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 6, `Evening`.*

## A new font set

The person highlights cullet-mono under Font sets and presses `n` for New font set. Under Text font, Regular is the face the console uses for ordinary text. The first choice fills in the active styles from the same family. The person can change each style separately.

A style without its own font shows `Synthetic (from regular)`. To draw bold, vtium thickens the regular letter. For italic, it slants the letter. For bold italic, it does both, even when Bold has a font of its own. If a chosen style lacks a letter, vtium draws that letter the same way.

Regular describes a style. Under Additional fonts, Scripts can hold several fonts for different writing systems. For example, a person who writes mostly in Arabic can choose an Arabic font for Regular. Someone who uses Cullet Mono for Regular can add an Arabic font under Scripts for letters Cullet Mono lacks.

`No extra font` leaves the characters of that role to the fonts already in the set. Fallback is the last font vtium tries.

Under Drawing, each row covers a group of characters. An inherited row shows the set's choice. The default is vtium's own shapes, called sprites. Auto uses sprites where the font lacks a character. None shows the missing character marker for the whole group. A setting in `vtium.conf` takes priority.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 5 not saved · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 New font set

 Text font
   Regular            Choose a font
   Bold               Synthetic (from regular)
   Italic             Synthetic (from regular)
   Bold italic        Synthetic (from regular)
 Additional fonts     Each font adds characters the ones above lack.
   Scripts            No extra font
   Symbols and icons  No extra font
   Emoji              No extra font
   Fallback           None
 Drawing
   Box drawing        vtium sprites (inherited)
   Block elements     vtium sprites (inherited)
   Braille            vtium sprites (inherited)
   Sextants           vtium sprites (inherited)
   Octants            vtium sprites (inherited)
   Legacy computing   vtium sprites (inherited)

   Name               new-font-set
   Add this font set




────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Back  [Enter] Choose  [Ctrl+Z] Undo  [F1] About font sets  [Ctrl+S] Save  [.] More  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Bold headings on rows 5, 10, and 15. Highlighted: the Looks tab, row 6, `Regular  Choose a font`.*

Enter on a font role lists active fonts. The list shows the file type and spacing and marks fonts in use. Ctrl+A includes hidden families. F1 gives the file path. Other… lets the person type a name. Enter on the last row adds the set to the draft. Here the person presses Esc to leave the form unchanged.

To edit a set for Evening alone, the person opens Evening's card and presses `e` for Edit set. When another look shares the set or a package supplies it, keeping the edit gives Evening its own copy. Undo takes back the copy and the assignment together.

To change a personal set for all its looks, the person opens the set under Font sets and chooses `[e] Edit roles`. Editing a packaged set here makes a copy without assigning it to a look.

## Effects

Alt+E opens Effects. A vtlook chooses filters in two layers. The color layer is built into vtium: gamma, contrast, tint, color-blind, cube, which reads a `.cube` color table, and levels. Both drawing paths draw it. The spatial layer is shader files, and vtium ships five: scanlines, sharpen, mask, curvature and glow. The GPU path draws every spatial filter. The CPU path draws only the package's scanlines and mask, which read nothing but the pixel they write. [ADR-1304](https://github.com/vtium/vtium/blob/main/docs/architecture/render/ADR-1304-vtium-s-frame-filters-are-built-in-and-a-vtlook-file-chooses-them-and-sets-their-parameters.md) decides both layers.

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
  sharpen.vts… ● active         │ │                                                               │
 Filters                        │ │                                                               │
  gamma       color: CPU+GPU    │ │                                                               │
  contrast    color: CPU+GPU    │ │                                                               │
  tint        color: CPU+GPU    │ └───────────────────────────────────────────────────────────────┘
  color-blind color: CPU+GPU    │ This terminal cannot display images, so effects cannot be
  cube        color: CPU+GPU    │ previewed here.
 Deactivate the color map sepia.cube? Evening uses the color map through the vtlook sepia. After you
 save, these looks draw with no filter.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [y] Yes  [Esc] Cancel
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Effects tab, row 11, `sepia.cube ● active`.*

## Planned: editing vtlooks and the shader filters

The Effects tab reads vtlooks and shaders and does not yet make or change them. A shader's detail already comes from the `#pragma vtium` header of its file: its help line, its license, and each parameter's kind, range and default. [ADR-1304](https://github.com/vtium/vtium/blob/main/docs/architecture/render/ADR-1304-vtium-s-frame-filters-are-built-in-and-a-vtlook-file-chooses-them-and-sets-their-parameters.md) plans the rest, and the TUI cannot draw those screens yet:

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
│  Save runs sudo vtium-config apply and asks for your password if needed.                         │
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
