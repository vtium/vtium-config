# History and several configurations

History lists four snapshots of padnoir, each named for the time a save replaced the file. From newest to oldest, the times are 11:30, 11:00, 10:20, and 09:40 on 2026-11-28. The current configuration has two display groups and no unsaved changes.

## History

File › History lists the snapshots newest first. The file saved at 10:20 appears under 11:00, when the save in [chapter 5](05-looks-and-effects.md) replaced it. File › Revert to saved goes back to the installed file.

The person wants to see the configuration before Evening and work existed. Ctrl+R opens History on the newest snapshot. Down moves to 11:00.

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
│ Revert to saved… · none           │┌─────────────────────────────────────────┐
│ History                  Ctrl+R › ││ The newest snapshot  2026-11-28 11:30   │
├───────────────────────────────────┤│ 2026-11-28 11:00                        │
│ Quit                          q   ││ 2026-11-28 10:20                        │
└───────────────────────────────────┘│ 2026-11-28 09:40                        │
                                     └─────────────────────────────────────────┘
 the active terminal.         └┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┘           └────────────────────────┘
 1 keyboard and 1 display are in no route yet.
 ──────────────────────────────────────────────────────────────────────────────────────────────────
 NEW ROUTE    Pick an input device and a display. Press [a] to add the route.
 ╔═════════════════╗          ╔══════════════════════════════╗           ╔═════════════════╗
 ║ Display         ║          ║ Display group                ║           ║ Input           ║
 ║ Choose… [Enter] ║          ║ new: display-group-1         ║           ║ Choose… [Enter] ║
 ╚═════════════════╝          ╚══════════════════════════════╝           ╚═════════════════╝

────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Close  [Enter] Pick                                                                 [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H, and in the menu the letters N, O, P, E, H and Q. The greyed items' letters are not marked. Highlighted: the Flow tab, and in the submenu `2026-11-28 11:00`.*

Enter opens the snapshot. The sheet says when padnoir replaced the file. Pressing `v` shows the changes the snapshot would make. Pressing `a` loads it, and Esc returns to the page. [ADR-1403](https://github.com/vtium/vtium/blob/main/docs/architecture/platform/ADR-1403-vtium-conf-holds-the-configuration-as-one-flow-from-the-displays-to-the-input-devices-and-vtium-config-draws-it.md) D11 describes these actions.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 CONFIGURATION   policy open: keyboards that the rules don't identify go to the active terminal
 DISPLAYS                     DISPLAY GROUPS                             INPUTS
       ┌ Snapshot of 2026-11-28 11:00 ─────────────────────────────────────────────────── × ┐
       │ Installed until 2026-11-28 11:00. Then padnoir replaced the file.                  │
       │                                                                                    │
       │ [v] View changes       the snapshot against the open document, read-only           │
       │ [a] Use this snapshot  loads it as one change, which [Ctrl+Z] undoes               │
       └────────────────────────────────────────────────────────────────────────────────────┘
 ┌──────────────────┐         ┌──────────────────────────────┐           ┌────────────────────────┐
 │ eDP-1            │────────►│ work                         │◄─┬────────│ Laptop keys            │
 │ by its connector │         │ look Evening · VT 2          │  ┆        │ AT Translated Set 2 k… │
 └──────────────────┘         └──────────────────────────────┘  ┆        └────────────────────────┘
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

────────────────────────────────────────────────────────────────────────────────────────────────────
 [v] View changes  [a] Use this snapshot  [Esc] Close  [Ctrl+S] Save
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab.*

View changes compares the snapshot with the open document. A red line would leave the document and a green one would come in. Here the snapshot removes Evening, work, and the VT assignments. Farther down, it removes the keyboard's label Laptop keys. Pressing `w` switches between the changes and the whole file. Esc returns to the snapshot.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Snapshot of 2026-11-28 11:00  against the open document, read-only  ✓ Changes only    Whole file

 @@ [look Evening]
   7 -[look Evening]
   7 -vtlook = sepia
   7 -palette = nord
   7 -font-name = dejavu-sans-mono
   7 -

 @@ [display-group console]
     7  [display-group console]
   8 -vt = 1
     8  look = My-Look

 @@ [display-group work]
   9 -[display-group work]
   9 -vt = 2
   9 -look = Evening
   9 -

 @@ [rules]
     9  [rules]
    10  display connector:pci-0000:00:02.0/eDP-1 -> console
  11 -display connector:pci-0000:00:02.0/eDP-1 -> work
    11  input id:0001:0001 -> console
                                                                              lines 1 to 23 of 37
────────────────────────────────────────────────────────────────────────────────────────────────────
 [w] Whole file  [Esc] Back  [Ctrl+S] Save                                            [Ctrl+C] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab. In color, the `-` rows are red.*

Pressing `a` restores the snapshot as one change. The Flow tab shows the single route from 10:20. The installed file stays as it is until Save.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 3 problems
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
 Restored the snapshot of 2026-11-28 11:00 as 1 change. Press [Ctrl+Z] to undo.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Space] Pick  [Enter] Open  [a] Add route  [Ctrl+S] Save  [.] More            [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab.*

The person leaves this change in padnoir for now. A snapshot holds only vtium.conf, so restoring it leaves the font sets and their activation unchanged.

## A second and a third configuration

The person also keeps configurations that padnoir does not install. kiosk-test is for a kiosk machine at work, and travel is a copy of padnoir to try changes on. A configuration is a whole vtium.conf, so one built on padnoir can be copied to another machine and installed there.

File › New… asks for a name and a starting point. The person replaces the suggested name with kiosk-test, moves down to Start, and selects vtium's defaults. The previously open configuration keeps its changes.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
  ┌ New configuration ──────────────────────────────────────────────────────────────────────── × ┐
  │ Name    kiosk-test                                                                           │
  │                                                                                              │
  │ Start   ○ from the installed configuration in /etc/vtium/vtium.conf                          │
  │         ● from vtium's defaults, with all settings reset and one look named default          │
  │                                                                                              │
  │ Reopen padnoir with 1 unsaved change from File › Open.                                       │
  └──────────────────────────────────────────────────────────────────────────────────────────────┘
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
 [Enter] Make  [↑↓] Field  [Esc] Cancel  [Ctrl+S] Save                                [Ctrl+C] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, and `● from vtium's defaults` in the sheet.*

Enter creates kiosk-test and opens it. The top row counts eight changes against the installed file. The Flow tab starts with no routes. NEW ROUTE offers a display group named console.

The person presses Enter on Display, chooses All displays, and presses `a` to add the route. The new configuration now has nine changes. File › Open lists it, so the rest of the wiring can wait.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help            kiosk-test ● 9 not saved
────────────────────────────────────────────────────────────────────────────────────────────────────
 CONFIGURATION   policy open: keyboards that the rules don't identify go to the active terminal
 DISPLAYS                     DISPLAY GROUPS                             INPUTS
 ┌──────────────────┐         ┏━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┓
 │ All displays     │━━━━━━━━▶┃ console                      ┃
 │ every display    │         ┃ default look · every VT      ┃
 └──────────────────┘         ┗━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┛

                              ┌──────────────────────────────┐           ┌────────────────────────┐
                              │ Nowhere                      │◄──────────│ All input devices      │
                              │ displays off, inputs ignored │           │ keyboards, pointers a… │
                              └──────────────────────────────┘           └────────────────────────┘
 2 keyboards and 1 pointer are in no route yet.
 ──────────────────────────────────────────────────────────────────────────────────────────────────
 NEW ROUTE    Pick an input device and a display. Press [a] to add the route.
 ╔═════════════════╗          ╔══════════════════════════════╗           ╔═════════════════╗
 ║ Display         ║          ║ Display group                ║           ║ Input           ║
 ║ Choose… [Enter] ║          ║ new: display-group-1         ║           ║ Choose… [Enter] ║
 ╚═════════════════╝          ╚══════════════════════════════╝           ╚═════════════════╝

 ──────────────────────────────────────────────────────────────────────────────────────────────────
 PARTS
 DISPLAYS
 ╔═════════════════╗  ┌──────────────────────────┐  ┌──────────────────────────┐
 ║ Add display     ║  │ eDP-1                    │  │ HDMI-A-1                 │
 ║ Choose… [Enter] ║  │ in display group console │  │ in display group console │
 Added the route of the display group console.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Space] Pick  [Enter] Open  [a] Add route  [Ctrl+S] Save  [.] More            [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab.*

Next the person creates travel from the installed configuration. The message reads `Created travel. kiosk-test still has 9 unsaved changes.` On travel's Looks tab, the person sets My-Look to 14 pt for the train. That change stays in travel.

## Opening and managing configurations

File › Open › lists the configurations, the open one checked. Opening another needs no question, because the one left keeps its changes.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help   travel ● 1 not saved · 3 problems
┌───────────────────────────────────┐───────────────────────────────────────────────────────────────
│ New…                              │┌──────────────────────────────┐
│ Open                            › ││   kiosk-test                 │
├───────────────────────────────────┤│   padnoir                    │
│ Undo: The look My-Look…  Ctrl+Z   ││ ✓ travel                     │
│ Redo · nothing to redo   Ctrl+Y   │├──────────────────────────────┤
├───────────────────────────────────┤│   Manage configurations…     │
│ Save…                    Ctrl+S   │└──────────────────────────────┘
│ Show changes                      │
│ Problems                  Alt+P   │
│ Edit as text…                     │
├───────────────────────────────────┤
│ Revert to saved…                  │
│ History                  Ctrl+R › │
├───────────────────────────────────┤
│ Quit                          q   │
└───────────────────────────────────┘
   latin1                         │ │red green yellow magenta cyan white                          │
   minspec-16                     │ │grey red green yellow magenta cyan white                     │
   proof                          │ │Bold text and italic text beside plain text.                 │
   tiny5                          │ │┌──────────┬──────────┐                                      │
 Color schemes                    │ ││ name     │ size     │                                      │
   legacy                         │ │├──────────┼──────────┤                                      │
   vga                            │ ││ plan.txt │ 1.8 KiB  │                                      │
   nord                           │ │└──────────┴──────────┘                                      │
   solarized                      │ └─────────────────────────────────────────────────────────────┘
   solarized-black                │ Pictures need a terminal with kitty graphics.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Close  [Enter] Pick                                                                 [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. In the menu, the letters N, O, U, S, c, P, E, R, H and Q. In the submenu, Manage configurations… has its M marked. Redo is greyed out, so its letter is not marked. Highlighted: the Looks tab.*

Manage configurations… opens the list of drafts in `~/.config/vtium/drafts/`. The sheet compares each draft with the installed file, `/etc/vtium/vtium.conf`. Here padnoir differs in five places. When padnoir is open, its undo history records the restore as one change.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help   travel ● 1 not saved · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
       ┌ Manage configurations ────────────────────────────────────────────────────────── × ┐
       │ kiosk-test     ● 9 not saved                                                       │
       │ padnoir        ● 5 not saved                                                       │
       │ travel         ● 1 not saved      open now                                         │
       │                                                                                    │
       │ The configurations are in ~/.config/vtium/drafts. /etc/vtium/vtium.conf holds the  │
       │                                                                                    │
       └────────────────────────────────────────────────────────────────────────────────────┘
     automatic size, terminus, b… │                [Enter] says which and why
   builtin               built in │
     automatic size, vtium-built… │ ┌ 1/4 Shell · Current VT font [s] Next ───────────────────────┐
 ▾ Font sets and pointer themes   │ │user@desk:~/notes$ ls -l                                     │
 Font sets                        │ │drwxr-xr-x  2 user user 4096 Nov 10 09:12 drafts             │
   broken                         │ │-rw-r--r--  1 user user 1823 Nov 10 09:14 plan.txt           │
   cullet-mono     1 font missing │ │-rwxr-xr-x  1 user user  512 Nov  9 17:40 build.sh           │
   dejavu-sans-mono               │ │user@desk:~/notes$ colors                                    │
   latin1                         │ │red green yellow magenta cyan white                          │
   minspec-16                     │ │grey red green yellow magenta cyan white                     │
   proof                          │ │Bold text and italic text beside plain text.                 │
   tiny5                          │ │┌──────────┬──────────┐                                      │
 Color schemes                    │ ││ name     │ size     │                                      │
   legacy                         │ │├──────────┼──────────┤                                      │
   vga                            │ ││ plan.txt │ 1.8 KiB  │                                      │
   nord                           │ │└──────────┴──────────┘                                      │
   solarized                      │ └─────────────────────────────────────────────────────────────┘
   solarized-black                │ Pictures need a terminal with kitty graphics.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Open  [F2] Rename…  [Del] Delete…  [Esc] Close  [Ctrl+Z] Undo  [.] More      [Ctrl+C] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, and the row `travel  ● 1 not saved  open now`.*

The person can press F2 to rename a configuration or Del to delete one. Before deleting the open configuration, they have to open another one.

The person selects kiosk-test and presses Del. The question names the configuration, its font sets, and the number of unsaved changes. Deleting the draft leaves `/etc` alone.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help   travel ● 1 not saved · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
       ┌ Manage configurations ────────────────────────────────────────────────────────── × ┐
       │ kiosk-test     ● 9 not saved                                                       │
       │ padnoir        ● 5 not saved                                                       │
       │ travel         ● 1 not saved      open now                                         │
       │                                                                                    │
       │ The configurations are in ~/.config/vtium/drafts. /etc/vtium/vtium.conf holds the  │
       │                                                                                    │
       └────────────────────────────────────────────────────────────────────────────────────┘
     automatic size, terminus, b… │                [Enter] says which and why
   builtin               built in │
     automatic size, vtium-built… │ ┌ 1/4 Shell · Current VT font [s] Next ───────────────────────┐
 ▾ Font sets and pointer themes   │ │user@desk:~/notes$ ls -l                                     │
 Font sets                        │ │drwxr-xr-x  2 user user 4096 Nov 10 09:12 drafts             │
   broken                         │ │-rw-r--r--  1 user user 1823 Nov 10 09:14 plan.txt           │
   cullet-mono     1 font missing │ │-rwxr-xr-x  1 user user  512 Nov  9 17:40 build.sh           │
   dejavu-sans-mono               │ │user@desk:~/notes$ colors                                    │
   latin1                         │ │red green yellow magenta cyan white                          │
   minspec-16                     │ │grey red green yellow magenta cyan white                     │
   proof                          │ │Bold text and italic text beside plain text.                 │
   tiny5                          │ │┌──────────┬──────────┐                                      │
 Color schemes                    │ ││ name     │ size     │                                      │
   legacy                         │ │├──────────┼──────────┤                                      │
   vga                            │ ││ plan.txt │ 1.8 KiB  │                                      │
   nord                           │ └─────────────────────────────────────────────────────────────┘
   solarized                      │ Pictures need a terminal with kitty graphics.
 Delete kiosk-test with its font sets and 9 changes not saved? /etc does not change.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [y] Yes  [Esc] Cancel
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, the row `kiosk-test  ● 9 not saved`.*

Pressing `y` deletes kiosk-test. Enter opens padnoir again, with the restored snapshot still in the draft. The message says that travel keeps its one change.

## Deciding about the version

In padnoir the person returns to Flow with Alt+O and presses Ctrl+S. Save lists the changes to console, the rules, Evening, work, and the labels. The review also lists the font problems that remain.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
┌ Save to /etc/vtium/vtium.conf ──────────────────────────────────────────────────────────────── × ┐
│  What saving changes:                                                                            │
│    Display group console no longer sets vt.                                                      │
│    The section [rules] changes.                                                                  │
│    The look Evening is removed.                                                                  │
│    Display group work is removed.                                                                │
│    The section [labels] changes.                                                                 │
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
│  vtium on each VT reloads the new vtium.conf.                                                    │
│  Before the install, vtium-config offers a restart where a change needs one.                     │
│  Save runs sudo vtium-config apply and asks for your password if needed.                         │
│                                                                                                  │
│                                                                                                  │
│                                                                                                  │
│                                                                                                  │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Ctrl+S] Save  [w] Whole file  [Esc] Cancel  [f] Go to the font set  [F1] Help  [.] More  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab.*

The person decides to keep the installed configuration. Esc closes the review, and Ctrl+Z undoes the restore. Each configuration keeps its own undo history while vtium-config runs.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 CONFIGURATION   policy open: keyboards that the rules don't identify go to the active terminal
 DISPLAYS                     DISPLAY GROUPS                             INPUTS
 ┌──────────────────┐         ┏━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┓           ┌────────────────────────┐
 │ eDP-1            │━━━━━━━━▶┃ console                      ┃◀━┳━━━━━━━━│ Laptop keys            │
 │ by its connector │         ┃ look My-Look · VT 1          ┃  ┇        │ AT Translated Set 2 k… │
 └──────────────────┘         ┗━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┛  ┇        └────────────────────────┘
                                                                ┗┅┅┅┅┅┅┅┅roaming inputs

 ┌──────────────────┐         ┌──────────────────────────────┐           ┌────────────────────────┐
 │ eDP-1            │────────►│ work                         │◄─┬────────│ Laptop keys            │
 │ by its connector │         │ look Evening · VT 2          │  ┆        │ AT Translated Set 2 k… │
 └──────────────────┘         └──────────────────────────────┘  ┆        └────────────────────────┘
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
 Undone: the snapshot of 2026-11-28 11:00. [Ctrl+Y] redoes it.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Space] Pick  [Enter] Open  [a] Add route  [Ctrl+S] Save  [.] More            [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab.*

The two routes from the 11:30 save are back. History still lists four snapshots. The person keeps two configurations, padnoir and travel. Only travel has an unsaved change, the 14 pt size for My-Look.
