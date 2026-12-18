# Wiring displays and inputs in Flow

Where this chapter starts: the save of 2026-11-28 at 11:00 holds the look Evening, with DejaVu Sans Mono in the new font set dejavu-sans-mono, nord and the vtlook sepia: `padnoir · 3 problems`. No terminal uses Evening yet. History lists three versions.

vtium's configuration is one flow from the displays to the input devices. A path joins displays and inputs to a terminal, the group of consoles that vtium draws on those displays and that those inputs type into. The Flow tab draws the paths on one page in three sections. CONFIGURATION holds the paths of the file and the inputs that roam. NEW PATH builds a path, and PARTS lists the displays, terminals, inputs and looks to build it from. [ADR-1403](../../architecture/platform/ADR-1403-vtium-conf-holds-the-configuration-as-one-flow-from-the-displays-to-the-input-devices-and-vtium-config-draws-it.md) D7 decides the page. The person wants a second terminal, work, on VT 2, which draws with Evening on the same display and keyboard.

## Reading the page

vtium-config opens on the Flow tab. The page scrolls as a whole, and the arrow keys move the highlight from box to box. The highlighted box has a heavy border, here eDP-1. Below the paths, ROAMING holds the inputs that type into whichever terminal is on screen: every mouse and touchpad. A dashed branch under a terminal's keyboard shows that the roaming inputs reach that terminal too, while it is on screen. One line counts the devices no path holds yet, here HDMI-A-1 and the ThinkPad Extra Buttons.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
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
 ╔══════════════════════╗  ┌──────────────────────────┐  ┌─────────────┐
 ║ Display              ║  │ eDP-1                    │  │ HDMI-A-1    │
 ║ Add display… [Enter] ║  │ in display group console │  │ in no route │
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Space] Pick  [Enter] Open  [a] Add route  [Ctrl+S] Save  [.] More            [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, and the box eDP-1.*

Enter on a part of a path says what the part matches and where it goes. What a path joins changes only when the person revises the path with `e`.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Flow › eDP-1

 DISPLAY  eDP-1   by its connector
   Matched by      connector:pci-0000:00:02.0/eDP-1
   Where it goes   in display group console, every VT

 What a path joins changes only when you revise it: [e].



















────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Back  [e] Revise  [F1] Help  [Ctrl+F] Find                                          [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab.*

`d`, or Actions › Read devices again, reads the connected displays and inputs again. Nothing was plugged in or out, so the message row says "Device scan complete. No devices connected or disconnected since the last scan." Reading the devices changes nothing in the document. A device that came would show as a new part in PARTS, and the line would name it.

## Labels

Enter on a part in PARTS opens its detail, its label first, with the choices that narrow what it matches below. A label is a name of the person's own. vtium shows a display's label on the display when vtium-config identifies the displays.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Flow › eDP-1

 DISPLAY PART  eDP-1
   Label     none, [Enter] adds one     shown on the display when you identify the displays

 CHOOSE WHICH DISPLAYS THIS PART MATCHES  from the widest to the narrowest; [Enter] picks one
   ○ All displays   every display, connected now or later
   ○ eDP-1          by its connector
   ○ HDMI-A-1       by its connector

















────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Back  [Enter] Label  [F1] Help  [Ctrl+F] Find                                       [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, row 6, `Label  none, [Enter] adds one`.*

The person starts to type Laptop panel for eDP-1, then changes their mind. Esc leaves the label as it was.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Flow › eDP-1

 DISPLAY PART  eDP-1
   Label     Laptop panel_              [Enter] keeps it; blank removes it

 CHOOSE WHICH DISPLAYS THIS PART MATCHES  from the widest to the narrowest; [Enter] picks one
   ○ All displays   every display, connected now or later
   ○ eDP-1          by its connector
   ○ HDMI-A-1       by its connector

















────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Cancel  [Enter] Keep  [Backspace] Delete                                       [Ctrl+C] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, row 6, `Label  Laptop panel_`.*

On the keyboard's part they keep a label, Laptop keys. The label is a change like any other. The top row counts the five lines it adds to vtium.conf: a blank line, two lines of comment, the `[labels]` heading and the label itself. From now on the keyboard's boxes show Laptop keys above the device's name.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 5 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Flow › AT Translated Set 2 keyboard

 INPUT PART  AT Translated Set 2 keyboard
   Label     Laptop keys                shown in vtium-config

 CHOOSE WHICH INPUTS THIS PART MATCHES  from the widest to the narrowest; [Enter] picks one
   ○ All keyboards                          every keyboard, connected now or later
   ○ AT Translated Set 2 keyboard           built in
   ○ ThinkPad Extra Buttons                 platform-thinkpad_acpi
   ○ AT Translated Set 2 keyboard (by id)   id 0001:0001
   ○ ThinkPad Extra Buttons (by id)         id 17aa:5054














 The label is now “Laptop keys”.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Back  [Enter] Label  [Ctrl+Z] Undo  [F1] Help  [Ctrl+F] Find                        [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, row 6, `Label  Laptop keys`.*

## The terminal's card

Select a display group in Flow and press Enter to open its card. The card shows which font set and look the displays use. Press Enter on Name to rename the group or Esc to keep its name.

If the text looks too small on a mirrored display, highlight Pixel density (DPI). The card lists the density each display reports. The group shares one grid, so vtium uses the lowest density unless the configuration sets one. For example, a video capture device might report 69 DPI while the laptop panel reports 142 DPI. Press Enter, type `142`, then press Enter again to size text for the panel. At 13 pt the requested height changes from 12 pixels to 26.

The setting stays with the display group when you change looks. Clear the field with Backspace and press Enter to inherit the density from the look, the main settings or the displays, in that order.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 5 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Flow › console

 DISPLAY GROUP console · every VT
   Name                           console  [Enter] types a new name
   Look                           My-Look
   VTs                            every VT
   Consoles                       1
   Login                          Default: /bin/login -p
   If its display is unplugged    keep the sessions
   Switch on Enter                off
   Pixel density (DPI)            96 (inherited)

   Press [e] to edit this route.

 WHAT THIS DISPLAY GROUP DRAWS
   cullet-mono → My-Look → eDP-1
   Effects: No filter, the built-in vtlook, which changes no color.









────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Set  [e] Revise this route  [Esc] Back  [F1] Help  [Ctrl+F] Find  [Ctrl+S] Save   [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, row 6, `Name  console`.*

On a line with a few choices, the choices show in the line itself, and ◂ and ▸ step through them. The meaning of the highlighted line shows once below the card. Login starts the program each console of this terminal runs.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 5 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Flow › console

 DISPLAY GROUP console · every VT
   Name                           console
   Look                           My-Look
   VTs                            every VT
   Consoles                       1
   Login                          ● Default: /bin/login -p   ○ Other…
   If its display is unplugged    keep the sessions
   Switch on Enter                off
   Pixel density (DPI)            96 (inherited)

   Login: the program that each console of this display group starts.
   Press [e] to edit this route.

 WHAT THIS DISPLAY GROUP DRAWS
   cullet-mono → My-Look → eDP-1
   Effects: No filter, the built-in vtlook, which changes no color.








────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Set  [e] Revise this route  [Esc] Back  [F1] Help  [Ctrl+F] Find  [Ctrl+S] Save   [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, row 10, `Login  ● Default: /bin/login -p  ○ Other…`.*

Switch on Enter has no effect while the terminal runs on every VT, and the two lines below the card say so.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 5 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Flow › console

 DISPLAY GROUP console · every VT
   Name                           console
   Look                           My-Look
   VTs                            every VT
   Consoles                       1
   Login                          Default: /bin/login -p
   If its display is unplugged    keep the sessions
   Switch on Enter                ● off   ○ on
   Pixel density (DPI)            96 (inherited)

   Switch on Enter: [Enter] on a keyboard of this route switches to its VT.
   This group uses all VTs. Press [e] and select a VT to use Switch on Enter.
   Press [e] to edit this route.

 WHAT THIS DISPLAY GROUP DRAWS
   cullet-mono → My-Look → eDP-1
   Effects: No filter, the built-in vtlook, which changes no color.







────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Set  [e] Revise this route  [Esc] Back  [F1] Help  [Ctrl+F] Find  [Ctrl+S] Save   [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, row 12, `Switch on Enter  ● off  ○ on`.*

## Revising a path

The console runs on every VT, so it must give VT 2 up to work. On a path that is in the configuration, Enter on VTs only says "Press [e] to revise the route and change the VTs." So the person presses `e`, which takes console's path out of CONFIGURATION into NEW PATH. Its parts there have dashed borders, and the ✓ in PARTS marks each part the new path holds.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 5 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 ┌┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┐         ┏┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┓           ┌┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┐
 ┆ eDP-1            ┆┅┅┅┅┅┅┅┅▶┇ console                      ┇◀┅┅┅┅┅┅┅┅┅┅┆ Laptop keys            ┆
 ┆ by its connector ┆         ┇ look My-Look · every VT      ┇           ┆ AT Translated Set 2 k… ┆
 └┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┘         ┗┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┛           └┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┘

 ──────────────────────────────────────────────────────────────────────────────────────────────────
 PARTS
 DISPLAYS
 ╔══════════════════════╗  ┌─────────────┐  ┌─────────────┐
 ║ Display              ║  │ ✓ eDP-1     │  │ HDMI-A-1    │
 ║ Add display… [Enter] ║  │ in no route │  │ in no route │
 ╚══════════════════════╝  └─────────────┘  └─────────────┘

 TERMINALS
 ╔════════════════════════════╗  ┌────────────────────────┐
 ║ Display group              ║  │ Active terminal        │
 ║ Add display group… [Enter] ║  │ the terminal on screen │
 ╚════════════════════════════╝  └────────────────────────┘

 INPUTS
 ╔════════════════════╗  ┌──────────────────────────────┐  ┌────────────────────────────┐
 ║ Input              ║  │ ✓ Laptop keys                │  │ SynPS/2 Synaptics TouchPad │
 ║ Add input… [Enter] ║  │ AT Translated Set 2 keyboard │  │ roaming · built in         │
 ╚════════════════════╝  └──────────────────────────────┘  └────────────────────────────┘

 Change console's route in NEW ROUTE. Press [a] to add it back.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Space] Pick  [Enter] Open  [a] Add route  [Ctrl+S] Save  [.] More            [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, and the box console in NEW PATH.*

Enter on NEW PATH's terminal opens the same card, where every line can change. Enter on VTs opens a list box, and the person keeps VT 1.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 5 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Flow › NEW ROUTE

 NEW ROUTE'S DISPLAY GROUP · every VT
   Name                           console
   Look                           My-Look
   VTs                            every VT
   Consoles                    ┌────────────┐
   Login                       │ ● every VT │in/login -p
   If its display is unplugged │ ○ VT 1     │ssions
   Switch on Enter             │ ○ VT 2     │
   Display eDP-1               │ ○ VT 3     │
   Input AT Translated Set 2 ke│ ○ VT 4     │
                               │ ○ VT 5     │
   [Space] on a part in PARTS j│ ○ VT 6     │r] on a part here takes it out.
                               │ ○ VT 7     │
 WHAT THIS DISPLAY GROUP DRAWS │ ○ VT 8     │
   Font set cullet-mono  →  loo│ ○ VT 9     │eDP-1
   Effects: No filter, the buil│ ○ VT 10    │hich changes no color.
                               │ ○ VT 11    │
                               │ ○ VT 12    │
                               └────────────┘





────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Pick  [Esc] Back  [Ctrl+Z] Undo  [F1] Help  [Ctrl+F] Find                         [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, row 11, `○ VT 1`.*

Esc goes back to the page, and `a` adds the path back to CONFIGURATION. The configuration now differs from the saved file by the label and console's `vt = 1`. Had `a` added the path back unchanged, the configuration would be as it was.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 6 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 ┌──────────────────┐         ┏━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┓           ┌────────────────────────┐
 │ eDP-1            │━━━━━━━━▶┃ console                      ┃◀━┳━━━━━━━━│ Laptop keys            │
 │ by its connector │         ┃ look My-Look · VT 1          ┃  ┇        │ AT Translated Set 2 k… │
 └──────────────────┘         ┗━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┛  ┇        └────────────────────────┘
                                                                ┗┅┅┅┅┅┅┅┅roaming inputs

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
 ╚══════════════════════╝  └──────────────────────────┘  └─────────────┘
 Added the route of the display group console.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Space] Pick  [Enter] Open  [a] Add route  [Ctrl+S] Save  [.] More            [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, and the box console.*

## A new path

NEW PATH builds a path in three places: a display, a terminal and an input. Space on a part in PARTS picks it into NEW PATH. The person starts with eDP-1, but NEW PATH's terminal still runs on every VT, and a display can be in only one path for each VT. So the message row says why eDP-1 cannot join.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 6 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 ┌──────────────────┐         ┌──────────────────────────────┐           ┌────────────────────────┐
 │ eDP-1            │────────►│ console                      │◄─┬────────│ Laptop keys            │
 │ by its connector │         │ look My-Look · VT 1          │  ┆        │ AT Translated Set 2 k… │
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

 ──────────────────────────────────────────────────────────────────────────────────────────────────
 PARTS
 DISPLAYS
 ╔══════════════════════╗  ┏━━━━━━━━━━━━━━━━━━━━━━━━━━┓  ┌─────────────┐
 ║ Display              ║  ┃ eDP-1                    ┃  │ HDMI-A-1    │
 ║ Add display… [Enter] ║  ┃ in display group console ┃  │ in no route │
 ╚══════════════════════╝  ┗━━━━━━━━━━━━━━━━━━━━━━━━━━┛  └─────────────┘
 eDP-1 is already in display group console on VT 1: one route for each VT.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Space] Pick  [Enter] Open  [a] Add route  [Ctrl+S] Save  [.] More            [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, and the part eDP-1.*

An empty place in NEW PATH, or a template in PARTS, opens a maker, which offers the choices for that place. Enter on NEW PATH's terminal offers a terminal of the path's own, the active terminal, or Nowhere.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 6 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Flow › Display group

 ADD A DISPLAY GROUP   Where should this route go?
   ○ New display group…   a terminal of its own
   ○ Active terminal      the terminal on screen
   ○ Nowhere              displays off, inputs ignored




















────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Back  [Enter] Choose  [Ctrl+Z] Undo  [F1] Help  [Ctrl+F] Find                       [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab.*

New terminal… opens the new terminal's card. The person names it work. The Look line opens a list box of the looks the configuration holds, and the person keeps Evening.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 6 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Flow › NEW ROUTE

 NEW ROUTE'S DISPLAY GROUP · every VT
   Name                           work
   Look                           default look
   VTs                         ┌────────────────┐
   Consoles                    │ ● default look │
   Login                       │ ○ My-Look      │ogin -p
   If its display is unplugged │ ○ Evening      │ns
   Switch on Enter             └────────────────┘

   [Space] in PARTS adds a part. [Enter] on a part here takes the part out.

 WHAT THIS DISPLAY GROUP DRAWS
   Font set from vtium.conf  →  default look (built in)  →  no display
   Effects: No filter, the built-in vtlook, which changes no color.










────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Pick  [Esc] Back  [Ctrl+Z] Undo  [F1] Help  [Ctrl+F] Find                         [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, row 11, `○ Evening`.*

They give work VT 2 in the same way. The card says what the terminal will draw, and how a part joins the path: Space on a part in PARTS joins it.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 6 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Flow › NEW ROUTE

 NEW ROUTE'S DISPLAY GROUP · VT 2
   Name                           work
   Look                           Evening
   VTs                            VT 2
   Consoles                       1
   Login                          Default: /bin/login -p
   If its display is unplugged    keep the sessions
   Switch on Enter                off

   [Space] in PARTS adds a part. [Enter] on a part here takes the part out.

 WHAT THIS DISPLAY GROUP DRAWS
   Font set cullet-mono  →  look Evening  →  no display
   Effects: the vtlook sepia. The Effects tab shows its filters.










────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Back  [Enter] Set  [Ctrl+Z] Undo  [F1] Help  [Ctrl+F] Find                          [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, row 8, `VTs  VT 2`.*

Back on the page, Space on eDP-1 now picks it, and Space on Laptop keys picks the keyboard. The line under NEW PATH says that the path is complete.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 6 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 NEW ROUTE    This route is complete. Press [a] to add it.
 ┌┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┐         ┌┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┐           ┌┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┐
 ┆ eDP-1            ┆┄┄┄┄┄┄┄┄►┆ work                         ┆◄┄┄┄┄┄┄┄┄┄┄┆ Laptop keys            ┆
 ┆ by its connector ┆         ┆ look Evening · VT 2          ┆           ┆ AT Translated Set 2 k… ┆
 └┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┘         └┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┘           └┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┘

 ──────────────────────────────────────────────────────────────────────────────────────────────────
 PARTS
 DISPLAYS
 ╔══════════════════════╗  ┌──────────────────────────┐  ┌─────────────┐
 ║ Display              ║  │ ✓ eDP-1                  │  │ HDMI-A-1    │
 ║ Add display… [Enter] ║  │ in display group console │  │ in no route │
 ╚══════════════════════╝  └──────────────────────────┘  └─────────────┘

 TERMINALS
 ╔════════════════════════════╗  ┌────────────────────────┐  ┌───────────────────────┐
 ║ Display group              ║  │ Active terminal        │  │ terminal-1            │
 ║ Add display group… [Enter] ║  │ the terminal on screen │  │ a terminal of its own │
 ╚════════════════════════════╝  └────────────────────────┘  └───────────────────────┘

 INPUTS
 ╔════════════════════╗  ┏━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┓  ┌────────────────────────────┐
 ║ Input              ║  ┃ ✓ Laptop keys                ┃  │ SynPS/2 Synaptics TouchPad │
 ║ Add input… [Enter] ║  ┃ AT Translated Set 2 keyboard ┃  │ roaming · built in         │
 ╚════════════════════╝  ┗━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┛  └────────────────────────────┘
 Picked the AT Translated Set 2 keyboard. Press [a] to add.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Space] Pick  [Enter] Open  [a] Add route  [Ctrl+S] Save  [.] More            [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, and the part Laptop keys.*

`a` adds the path. CONFIGURATION now holds two paths on the same display and keyboard, console on VT 1 and work on VT 2. Ctrl+Alt+F1 and Ctrl+Alt+F2 switch between them.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help padnoir ● 12 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 CONFIGURATION   policy open: keyboards that the rules don't identify go to the active terminal
 DISPLAYS                     DISPLAY GROUPS                             INPUTS
 ┌──────────────────┐         ┌──────────────────────────────┐           ┌────────────────────────┐
 │ eDP-1            │────────►│ console                      │◄─┬────────│ Laptop keys            │
 │ by its connector │         │ look My-Look · VT 1          │  ┆        │ AT Translated Set 2 k… │
 └──────────────────┘         └──────────────────────────────┘  ┆        └────────────────────────┘
                                                                └┄┄┄┄┄┄┄┄roaming inputs

 ┌──────────────────┐         ┏━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┓           ┌────────────────────────┐
 │ eDP-1            │━━━━━━━━▶┃ work                         ┃◀━┳━━━━━━━━│ Laptop keys            │
 │ by its connector │         ┃ look Evening · VT 2          ┃  ┇        │ AT Translated Set 2 k… │
 └──────────────────┘         ┗━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┛  ┇        └────────────────────────┘
                                                                ┗┅┅┅┅┅┅┅┅roaming inputs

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
 Added the route of the display group work.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Space] Pick  [Enter] Open  [a] Add route  [Ctrl+S] Save  [.] More            [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, and the box work.*

### Other ways to choose a part

The Display maker offers every display first, then the ways to choose a display by.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help padnoir ● 12 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Flow › Display

 ADD A DISPLAY   Which displays should this route include?
   ○ All displays    every display, connected now or later
   OR CHOOSE BY
   ○ This display    one display by its EDID, on any port
   ○ Connector       the display on one connector, such as HDMI-A-1
   ○ Hub port        the display on one port of a DisplayPort hub
   ○ Graphics card   every display on one graphics card

















────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Back  [Enter] Choose  [Ctrl+Z] Undo  [F1] Help  [Ctrl+F] Find                       [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, row 8, `○ This monitor  one monitor by its EDID, on any port`.*

Each way lists the values that match a device now, then Other…. padnoir's panel gives no EDID here, so This monitor offers only Other…, and a line says so.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help padnoir ● 12 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Flow › Display

 THIS DISPLAY   each display lists what matches it now
   ○ Other…   type a value

   No device connected now gives a value: [Enter] on Other… types one.




















────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Pick  [Esc] Back  [Ctrl+Z] Undo  [F1] Help  [Ctrl+F] Find                         [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab.*

After Other… the person types the value. Enter keeps it, and Esc cancels the typing.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help padnoir ● 12 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Flow › Display

 THIS DISPLAY   each display lists what matches it now
   ○ Other…   edid:BOE:_

   No device connected now gives a value: [Enter] on Other… types one.




















────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Cancel  [Enter] Keep  [Backspace] Delete                                       [Ctrl+C] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, row 6, `○ Other…  edid:BOE:_`.*

The Input maker offers no input, all keyboards, all pointers or all input devices, then the ways to choose by.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help padnoir ● 12 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Flow › Input

 ADD AN INPUT   Which input devices should this route include?
   ○ No input                 display only, no keyboard or mouse
   ○ All keyboards            every keyboard, connected now or later
   ○ All mice and touchpads   mice, touchpads, trackballs
   ○ All input devices        keyboards, pointers and every other input
   OR CHOOSE BY
   ○ USB port                 devices plugged into one USB port
   ○ This one device          one device by its serial number, in any port
   ○ Model                    every device of one make and model
   ○ Bluetooth device         one paired Bluetooth device
   ○ Device name              devices that report a given name
   ○ Device type              touchscreens, tablets, joysticks and other kinds
   ○ udev property            devices with a given udev property (advanced)











────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Back  [Enter] Choose  [Ctrl+Z] Undo  [F1] Help  [Ctrl+F] Find                       [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, row 11, `○ USB port  devices plugged into one USB port`.*

The USB port picker lists what is plugged into each port. On padnoir, every input is built in, so each port is a path of the laptop's own.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help padnoir ● 12 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Flow › Input

 USB PORT   each port lists what is plugged into it now
   ○ path:platform-i8042-serio-0   AT Translated Set 2 keyboard
   ○ path:platform-i8042-serio-1   SynPS/2 Synaptics TouchPad
   ○ path:platform-thinkpad_acpi   ThinkPad Extra Buttons
   ○ path:LNXPWRBN/button/input0   Power Button
   ○ Other…                        type a value


















────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Pick  [Esc] Back  [Ctrl+Z] Undo  [F1] Help  [Ctrl+F] Find                         [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab.*

## The other inputs

The last of PARTS's input boxes, 1 other input, folds the inputs that are neither keyboards nor pointers. Enter lists them, each with the rule that catches it. None of them types into a terminal.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help padnoir ● 12 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Flow › other inputs

 OTHER INPUTS   none goes to a terminal: none is a keyboard or a pointer
   Power Button    no rule names this input






















────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Back  [Ctrl+Z] Undo  [F1] Help  [Ctrl+F] Find                                       [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab.*

## Saving the two terminals

Ctrl+S opens Save's review, which shows the lines the save changes: console's `vt = 1`, the head work, its two rules and the labels.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help padnoir ● 12 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
┌ Save to /etc/vtium/vtium.conf ──────────────────────────────────────────────────────────────── × ┐
│  12 changes · fonts unchanged                                                                    │
│                                                                                                  │
│  @@ [head console]                                                                               │
│     11  [head console]                                                                           │
│     12 +vt = 1                                                                                   │
│     13  look = My-Look                                                                           │
│  @@ [head work]                                                                                  │
│     14 +[head work]                                                                              │
│     15 +vt = 2                                                                                   │
│     16 +look = Evening                                                                           │
│     17 +                                                                                         │
│  @@ [rules]                                                                                      │
│     18  [rules]                                                                                  │
│     19  display connector:pci-0000:00:02.0/eDP-1 -> console                                      │
│     20 +display connector:pci-0000:00:02.0/eDP-1 -> work                                         │
│     21  input id:0001:0001 -> console                                                            │
│     22 +input id:0001:0001 -> work                                                               │
│     23  input class:mouse -> roaming                                                             │
│     24  input class:touchpad -> roaming                                                          │
│  @@ [rules]                                                                                      │
│     26  input class:trackball -> roaming                                                         │
│     27  input class:pointingstick -> roaming                                                     │
│     28 +                                                                                         │
│     29 +# The person's own names for displays and inputs. vtium shows a                          │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Ctrl+S] Save  [w] Whole file  [Esc] Cancel  [F1] Help  [Ctrl+F] Find                     [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab.*

Ctrl+S again asks first whether to restart vtium, on a screen of the TUI, under the title "Restart vtium so that the new file applies in full now?". The vtium on VT 1 reloads the new file, but a reload does not yet start a head again, so the changes to the heads and the rules wait for a restart, and the question names those keys. vtium has not run on VT 2 before, so the question also offers to start it there. Its yes reads "[y] Yes: start vtium on VT 2, and restart it on VT 1.", with a line that says the sessions keep running but each screen loses its scrollback. Other lines say that vtium-config enables vtium on VT 2 for head work either way, and that vtium on VT 1 reloads the new file either way. The person answers `y`. sudo asks for the password once, the only time the TUI steps aside. The privileged step installs the file, asks the vtium on VT 1 to reload, enables vtium on VT 2 with `vtium console enable`, and starts and restarts it. Save's last screen says that VT 1 reloaded the new file and that "vtium now runs with the new file on VTs 1 and 2.", and `[o]` there shows what each command printed. Enter goes back to the tab, where the message row reads "Saved /etc/vtium/vtium.conf: 12 changes. History keeps the old file. [F1] More".

### When a save would leave nobody typing

A configuration needs at least one complete path: a connected display that goes to a terminal a connected keyboard reaches. Had the person taken out every path, the check would refuse the file. The review would list the problem under "1 problem to fix: vtium check-config refuses the file as it is." and then say what the person can do. One of the choices is to save anyway, and the review warns that after a restart, nobody at this machine may be able to type into vtium. Ctrl+S would then ask on the message row: "Save anyway? No complete route: nobody at this machine may be able to type." A yes saves the file all the same.

### A page from another machine

The same page draws other kinds of machines. A lab machine can give each of three displays its own terminal, with the keyboards of one USB port each. The screen below is the Flow tab's baseline of that machine, which comes from the mock-up catalog's example pages, not from padnoir.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                                 lab
────────────────────────────────────────────────────────────────────────────────────────────────────
 CONFIGURATION   policy closed: vtium ignores keyboards that the rules don't identify
 DISPLAYS                     DISPLAY GROUPS                             INPUTS
 ┏━━━━━━━━━━━━━━━━━━┓         ┌──────────────────────────────┐           ┌────────────────────────┐
 ┃ DP-1             ┃━━━━━━━━▶│ station-1                    │◄──────────│ keyboards on USB 3.1   │
 ┃ MON0000001 · by… ┃         │ default look · every VT      │           │ every input on that p… │
 ┗━━━━━━━━━━━━━━━━━━┛         └──────────────────────────────┘           └────────────────────────┘

 ┌──────────────────┐         ┌──────────────────────────────┐           ┌────────────────────────┐
 │ DP-2             │────────►│ station-2                    │◄──────────│ keyboards on USB 3.2   │
 │ MON0000002 · by… │         │ default look · every VT      │           │ every input on that p… │
 └──────────────────┘         └──────────────────────────────┘           └────────────────────────┘

 ┌──────────────────┐         ┌──────────────────────────────┐           ┌────────────────────────┐
 │ HDMI-A-1         │────────►│ station-3                    │◄──────────│ keyboards on USB 3.3   │
 │ MON0000003 · by… │         │ default look · every VT      │           │ every input on that p… │
 └──────────────────┘         └──────────────────────────────┘           └────────────────────────┘
 Every connected device is in a route.
 ──────────────────────────────────────────────────────────────────────────────────────────────────
 NEW ROUTE    Pick an input device and a display. Press [a] to add the route.
 ╔═════════════════╗          ╔══════════════════════════════╗           ╔═════════════════╗
 ║ Display         ║          ║ Display group                ║           ║ Input           ║
 ║ Choose… [Enter] ║          ║ new: terminal-1              ║           ║ Choose… [Enter] ║
 ╚═════════════════╝          ╚══════════════════════════════╝           ╚═════════════════╝

 ──────────────────────────────────────────────────────────────────────────────────────────────────
 PARTS
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Space] Pick  [Enter] Open  [a] Add route  [Ctrl+S] Save  [.] More            [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, and the box DP-1.*

Where it leaves you: the save of 2026-11-28 at 11:30 holds two terminals on eDP-1 and the keyboard's label Laptop keys: `padnoir · 3 problems`. console runs on VT 1 with My-Look, and work on VT 2 with Evening. History lists four versions.
