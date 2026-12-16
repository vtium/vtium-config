# History and several configurations

Where this chapter starts: nothing has changed since the save of 2026-11-28 11:30: `padnoir · 4 problems`. History lists four versions, each at the time a save replaced it: 11:30, 11:00, 10:20 and 09:40 on 2026-11-28.

## History

File › History › lists the versions that saves replaced, newest first. Each entry is the time a save replaced that version, so the file saved at 10:20 is listed at 11:00, when the save of [chapter 5](05-looks-and-effects.md) replaced it. The version installed now is not in the list, since Revert to saved goes back to it.

The person wants to see how far padnoir has come since 10:20, before Evening and work existed. File › History opens on the newest entry, and Down moves to 11:00.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
┌──────────────────────────────────────────────┐────────────────────────────────────────────────────
│ New…                                         │ names types into the active terminal
│ Open                                       › │                         INPUTS
├──────────────────────────────────────────────┤─────────────┐           ┌────────────────────────┐
│ Undo · nothing to undo              Ctrl+Z   │             │◄─┬────────│ Laptop keys            │
│ Redo · nothing to redo              Ctrl+Y   │T 1          │  ┆        │ AT Translated Set 2 k… │
├──────────────────────────────────────────────┤─────────────┘  ┆        └────────────────────────┘
│ Save… · nothing to save             Ctrl+S   │                └┄┄┄┄┄┄┄┄roaming inputs
│ Show changes · none                          │
│ Problems                             Alt+P   │─────────────┐           ┌────────────────────────┐
│ Edit as text…                                │             │◄─┬────────│ Laptop keys            │
├──────────────────────────────────────────────┤T 2          │  ┆        │ AT Translated Set 2 k… │
│ Revert to saved… · nothing to drop           │┌──────────────────────┐ └────────────────────────┘
│ History                                    › ││ 2026-11-28 11:30     │┄roaming inputs
├──────────────────────────────────────────────┤│ 2026-11-28 11:00     │
│ Quit                                     q   ││ 2026-11-28 10:20     │ ┌────────────────────────┐
└──────────────────────────────────────────────┘│ 2026-11-28 09:40     │┄│ All mice and touchpads │
 These input devices go to    ┆ the terminal on └──────────────────────┘ │ mice, touchpads, trac… │
 the active terminal.         └┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┘           └────────────────────────┘
 1 keyboard and 1 display are in no route yet.
 ──────────────────────────────────────────────────────────────────────────────────────────────────
 NEW ROUTE    Pick an input device and a display. Press [a] to add the route.
 ╔═════════════════╗          ╔══════════════════════════════╗           ╔═════════════════╗
 ║ Display         ║          ║ Display group                ║           ║ Input           ║
 ║ Choose… [Enter] ║          ║ new: terminal-1              ║           ║ Choose… [Enter] ║
 ╚═════════════════╝          ╚══════════════════════════════╝           ╚═════════════════╝

────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Close  [Enter] Pick                                                                 [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H, and in the menu the letters N, O, P, E, H and Q. The greyed items' letters are not marked. Highlighted: the Flow tab, and in the submenu `2026-11-28 11:00`.*

Picking that entry opens a sheet that counts nothing and asks nothing. It says how long the version was installed: `Installed until 2026-11-28 11:00. Then padnoir replaced the file.` `[v]` shows what the version would change, and `[a]` uses it. Esc closes the sheet. [ADR-1403](../../architecture/platform/ADR-1403-vtium-conf-holds-the-configuration-as-one-flow-from-the-displays-to-the-input-devices-and-vtium-config-draws-it.md) D11 keeps History's words, View changes and Use this version.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 CONFIGURATION   policy open: keyboards that the rules don't identify go to the active terminal
 DISPLAYS                     DISPLAY GROUPS                             INPUTS
 ┏━━━━━┌ Snapshot of 2026-11-28 11:00 ─────────────────────────────────────────────────── × ┐─────┐
 ┃ eDP-│ Installed until 2026-11-28 11:00. Then padnoir replaced the file.                  │     │
 ┃ by i│                                                                                    │2 k… │
 ┗━━━━━│ [v] View changes       the snapshot against the open document, read-only           │─────┘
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
 ║ Choose… [Enter] ║          ║ new: terminal-1              ║           ║ Choose… [Enter] ║
 ╚═════════════════╝          ╚══════════════════════════════╝           ╚═════════════════╝

────────────────────────────────────────────────────────────────────────────────────────────────────
 [v] View changes  [a] Use this snapshot  [Esc] Close
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab.*

View changes shows the version against the open document in Show changes' form, read-only. A red line would leave the document and a green one would come in. Here every changed line is red, so using the version drops Evening, work and both terminals' VTs. The rest of the list, below the screen's edge, takes out the keyboard's label Laptop keys. `w` toggles the whole file, nothing here edits, and Esc goes back to the version's sheet.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Snapshot of 2026-11-28 11:00  against the open document, read-only  ✓ Changes only    Whole file

 @@ [look Evening]
   7 -[look Evening]
   7 -vtlook = sepia
   7 -palette = nord
   7 -font-name = cullet-mono
   7 -

 @@ [head console]
     7  [head console]
     8  look = My-Look
   9 -vt = 1

 @@ [head work]
   9 -[head work]
   9 -look = Evening
   9 -vt = 2

 @@ [rules]
     9  [rules]
    10  display connector:pci-0000:00:02.0/eDP-1 -> console
  11 -display connector:pci-0000:00:02.0/eDP-1 -> work
    11  input id:0001:0001 -> console
  12 -input id:0001:0001 -> work
                                                                              lines 1 to 23 of 29
────────────────────────────────────────────────────────────────────────────────────────────────────
 [w] Whole file  [Esc] Back                                                           [Ctrl+C] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab. In color, the `-` rows are red.*

`[a]` loads the version into the document as one change. No question comes first, because Ctrl+Z takes the change back and nothing is lost. The Flow page now shows the one path of 10:20, and the top row counts 13 lines that differ from the installed file.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help padnoir ● 13 not saved · 4 problems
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
 ║ Choose… [Enter] ║          ║ new: terminal-1              ║           ║ Choose… [Enter] ║
 ╚═════════════════╝          ╚══════════════════════════════╝           ╚═════════════════╝

 ──────────────────────────────────────────────────────────────────────────────────────────────────
 PARTS
 DISPLAYS
 ╔══════════════════════╗  ┌─────────────────────────┐  ┌────────────┐
 ║ Display              ║  │ eDP-1                   │  │ HDMI-A-1   │
 Restored the snapshot of 2026-11-28 11:00 as 1 change. Press [Ctrl+Z] to undo.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Space] Pick  [Enter] Open  [a] Add route  [Ctrl+S] Save  [.] More            [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab.*

The person leaves the version in padnoir for now, to decide later. A version holds only vtium.conf, so using it changes no font set and no active font.

## A second and a third configuration

The person also keeps configurations that padnoir does not install. kiosk-test is for a kiosk machine at work, and travel is a copy of padnoir to try changes on. A configuration is a whole vtium.conf, so one built on padnoir can be copied to another machine and installed there.

File › New… asks for a name and where the new configuration starts: from what is saved, or from vtium's defaults. The name starts as the machine's host name, made different from every configuration kept, and the person replaces it with kiosk-test. Down moves to the starting point, and the person picks vtium's defaults. The configuration that was open keeps its changes, so New never asks whether to throw them away.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help padnoir ● 13 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 C┌ New configuration ──────────────────────────────────────────────────────────────────────── × ┐
 D│ Name    kiosk-test                                                                           │
 ┏│                                                                                              │┐
 ┃│ Start   ○ from what is saved, /etc/vtium/vtium.conf                                          ││
 ┃│         ● from vtium's defaults: every setting at its default and one look, named default    ││
 ┗│                                                                                              │┘
  │ padnoir keeps its 13 changes, not saved; File › Open brings them back.                       │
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
 ║ Choose… [Enter] ║          ║ new: terminal-1              ║           ║ Choose… [Enter] ║
 ╚═════════════════╝          ╚══════════════════════════════╝           ╚═════════════════╝

 ──────────────────────────────────────────────────────────────────────────────────────────────────
 PARTS
 DISPLAYS
 ╔══════════════════════╗  ┌──────────────────────────┐  ┌─────────────┐
 ║ Display              ║  │ eDP-1                    │  │ HDMI-A-1    │
 ║ Add display… [Enter] ║  │ in display group console │  │ in no route │
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Make  [↑↓] Field  [Esc] Cancel                                               [Ctrl+C] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, and `● from vtium's defaults` in the sheet.*

Enter makes kiosk-test and opens it. From vtium's defaults, it holds vtium-config's short header, `version = 1` and one look named default, with every setting at its default. Its changes count against the installed file, as every configuration's do, so the top row counts 33. Its Flow page has no path yet, and NEW PATH offers a terminal named console.

vtium-config writes the new configuration to its drafts folder as soon as New makes it, so File › Open lists it at once. The person starts the kiosk's wiring: Enter on the display, All displays, and `[a]` adds the path to console. The rest of the wiring waits for the kiosk machine itself.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help           kiosk-test ● 34 not saved
────────────────────────────────────────────────────────────────────────────────────────────────────
 CONFIGURATION   policy open: keyboards that the rules don't identify go to the active terminal
 DISPLAYS                     DISPLAY GROUPS                             INPUTS
 ┌──────────────────┐         ┏━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┓
 │ All displays     │━━━━━━━━▶┃ console                      ┃
 │ every display, … │         ┃ default look · every VT      ┃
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
 ║ Choose… [Enter] ║          ║ new: terminal-1              ║           ║ Choose… [Enter] ║
 ╚═════════════════╝          ╚══════════════════════════════╝           ╚═════════════════╝

 ──────────────────────────────────────────────────────────────────────────────────────────────────
 PARTS
 DISPLAYS
 ╔══════════════════════╗  ┌──────────────────────────┐  ┌──────────────────────────┐
 ║ Display              ║  │ eDP-1                    │  │ HDMI-A-1                 │
 ║ Add display… [Enter] ║  │ in display group console │  │ in display group console │
 Added the route of the display group console.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Space] Pick  [Enter] Open  [a] Add route  [Ctrl+S] Save  [.] More            [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab.*

Then the person makes travel from what is saved. A copy of the installed file holds no change, so its top row shows its name and its problems with no ●. The message row says where kiosk-test's changes wait: `Made travel. kiosk-test keeps its 34 changes, not saved.` On travel's Looks tab, the person gives My-Look 14 pt for the train, which writes travel's draft.

## Opening and managing configurations

File › Open › lists the configurations, the open one checked. Opening another needs no question, because the one left keeps its changes.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help   travel ● 1 not saved · 4 problems
┌──────────────────────────────────────────┐────────────────────────────────────────────────────────
│ New…                                     │┌──────────────────────────────┐ console uses this look
│ Open                                   › ││   kiosk-test                 │
├──────────────────────────────────────────┤│   padnoir                    │
│ Undo font-size = 14 in My-Look  Ctrl+Z   ││ ✓ travel                     │
│ Redo · nothing to redo          Ctrl+Y   │├──────────────────────────────┤
├──────────────────────────────────────────┤│   Manage configurations…     │
│ Save…                           Ctrl+S   │└──────────────────────────────┘m vtium.conf
│ Show changes                             │       ○ 3 fonts not active
│ Problems                         Alt+P   │       [Enter] says which and why
│ Edit as text…                            │
├──────────────────────────────────────────┤in the console's current font ────────────────────────┐
│ Revert to saved…                         │                                                      │
│ History                                › │                                                      │
├──────────────────────────────────────────┤                                                      │
│ Quit                                 q   │                                                      │
└──────────────────────────────────────────┘                                                      │
   solarized-white                │ │                                                             │
   soft-black                     │ │                                                             │
   base16-dark                    │ │                                                             │
   base16-light                   │ │                                                             │
   paper                          │ │                                                             │
   dusk                           │ │                                                             │
   loose                          │ │                                                             │
   broken                         │ │                                                             │
 Pointer themes                   │ └─────────────────────────────────────────────────────────────┘
   vtium's own pictures           │ This terminal shows no pictures.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Close  [Enter] Pick                                                                 [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. In the menu, the letters N, O, U, S, c, P, E, R, H and Q. In the submenu, Manage configurations… has its M marked. Redo is greyed out, so its letter is not marked. Highlighted: the Looks tab.*

The submenu's last item, Manage configurations…, opens a sheet that opens, renames and deletes them. Each configuration shows its state against the installed file, as `vtium config draft list` prints it. They live under `~/.config/vtium/drafts/`, and `/etc/vtium/vtium.conf` holds what is saved.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help   travel ● 1 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Looks ┌ Manage configurations ────────────────────────────────────────────────────────── × ┐onsole
   My-L│ kiosk-test     ● 34 not saved                                                      │
   Even│ padnoir        ● 13 not saved                                                      │
 Font s│ travel         ● 1 not saved      open now                                         │
   brok│                                                                                    │
   cull│ They live in ~/.config/vtium/drafts. /etc/vtium/vtium.conf holds what is saved.    │
   lati│                                                                                    │
   mins└────────────────────────────────────────────────────────────────────────────────────┘
   proof                          │                [Enter] says which and why
   tiny5                          │
 Color schemes                    │ ┌ drawn in the console's current font ────────────────────────┐
   legacy                         │ │                                                             │
   vga                            │ │                                                             │
   nord                           │ │                                                             │
   solarized                      │ │                                                             │
   solarized-black                │ │                                                             │
   solarized-white                │ │                                                             │
   soft-black                     │ │                                                             │
   base16-dark                    │ │                                                             │
   base16-light                   │ │                                                             │
   paper                          │ │                                                             │
   dusk                           │ │                                                             │
   loose                          │ │                                                             │
   broken                         │ │                                                             │
 Pointer themes                   │ └─────────────────────────────────────────────────────────────┘
   vtium's own pictures           │ This terminal shows no pictures.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Open  [r] Rename…  [Del] Delete…  [Esc] Close  [Ctrl+Z] Undo  [.] More       [Ctrl+C] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, and the row `travel  ● 1 not saved  open now`.*

travel is open, so `d` or Del on it only says why it stays: `vtium-config cannot delete travel, because travel is open. Open another configuration first.` vtium-config always has a configuration open. `r` types a new name in place. The person starts on travel-2026, then keeps travel with Esc.

The kiosk work is done for today, and the person deletes kiosk-test. Delete asks once, on the message row, and names what is lost: the configuration's changes not saved and its font sets. It never touches `/etc`.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help   travel ● 1 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Looks ┌ Manage configurations ────────────────────────────────────────────────────────── × ┐onsole
   My-L│ kiosk-test     ● 34 not saved                                                      │
   Even│ padnoir        ● 13 not saved                                                      │
 Font s│ travel         ● 1 not saved      open now                                         │
   brok│                                                                                    │
   cull│ They live in ~/.config/vtium/drafts. /etc/vtium/vtium.conf holds what is saved.    │
   lati│                                                                                    │
   mins└────────────────────────────────────────────────────────────────────────────────────┘
   proof                          │                [Enter] says which and why
   tiny5                          │
 Color schemes                    │ ┌ drawn in the console's current font ────────────────────────┐
   legacy                         │ │                                                             │
   vga                            │ │                                                             │
   nord                           │ │                                                             │
   solarized                      │ │                                                             │
   solarized-black                │ │                                                             │
   solarized-white                │ │                                                             │
   soft-black                     │ │                                                             │
   base16-dark                    │ │                                                             │
   base16-light                   │ │                                                             │
   paper                          │ │                                                             │
   dusk                           │ │                                                             │
   loose                          │ │                                                             │
   broken                         │ └─────────────────────────────────────────────────────────────┘
 Pointer themes                   │ This terminal shows no pictures.
 Delete kiosk-test? Its 34 changes not saved and font sets are lost; /etc is untouched.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [y] Yes  [Esc] Cancel
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, and the row `kiosk-test  ● 34 not saved`.*

`y` deletes it, and the sheet says `Deleted kiosk-test. /etc/vtium/vtium.conf is untouched.` Enter on padnoir opens it again, where the version of 10:20 waits, and the message row says that travel keeps its change.

## Deciding about the version

Back in padnoir, Ctrl+S shows what saving the version of 10:20 would do: drop Evening, work and the label, and give console every VT again. Saving it would keep the file it replaces in History, so even that could be brought back.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help padnoir ● 13 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
┌ Save to /etc/vtium/vtium.conf ──────────────────────────────────────────────────────────────── × ┐
│  13 changes · fonts unchanged                                                                    │
│                                                                                                  │
│  @@ [look Evening]                                                                               │
│      7 -[look Evening]                                                                           │
│      7 -vtlook = sepia                                                                           │
│      7 -palette = nord                                                                           │
│      7 -font-name = cullet-mono                                                                  │
│      7 -                                                                                         │
│  @@ [head console]                                                                               │
│      7  [head console]                                                                           │
│      8  look = My-Look                                                                           │
│      9 -vt = 1                                                                                   │
│  @@ [head work]                                                                                  │
│      9 -[head work]                                                                              │
│      9 -look = Evening                                                                           │
│      9 -vt = 2                                                                                   │
│  @@ [rules]                                                                                      │
│      9  [rules]                                                                                  │
│     10  display connector:pci-0000:00:02.0/eDP-1 -> console                                      │
│     11 -display connector:pci-0000:00:02.0/eDP-1 -> work                                         │
│     11  input id:0001:0001 -> console                                                            │
│     12 -input id:0001:0001 -> work                                                               │
│     12  input class:mouse -> roaming                                                             │
│     13  input class:touchpad -> roaming                                                          │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Ctrl+S] Save  [w] Whole file  [Esc] Cancel  [F1] Help  [Ctrl+F] Find                     [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab. In color, the `-` rows are red.*

The person keeps padnoir as it is saved. Esc closes the review, and Ctrl+Z takes the version back out. Each configuration keeps its own undo history while vtium-config runs, so switching to kiosk-test and travel and back left padnoir's history whole.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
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
 ║ Choose… [Enter] ║          ║ new: terminal-1              ║           ║ Choose… [Enter] ║
 ╚═════════════════╝          ╚══════════════════════════════╝           ╚═════════════════╝
 Undid the snapshot of 2026-11-28 11:00. [Ctrl+Y] redoes it.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Space] Pick  [Enter] Open  [a] Add route  [Ctrl+S] Save  [.] More            [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab.*

Where it leaves you: padnoir is the file of 2026-11-28 11:30 again, with two terminals: `padnoir · 4 problems`. The person keeps two configurations, padnoir and travel, and travel holds one change not saved, My-Look at 14 pt. History lists four versions.
