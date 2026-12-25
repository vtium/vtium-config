# Wiring displays and inputs in Flow

The save of 2026-11-28 at 11:00 adds Evening, a look with DejaVu Sans Mono, the nord color scheme, and the sepia effect. No display group uses Evening yet. History lists three snapshots, and the top row reads `padnoir · 3 problems`.

A route joins displays and input devices through a display group. The Flow tab shows the current routes under CONFIGURATION. NEW ROUTE holds a route while the person builds or revises it. PARTS lists the displays, groups, inputs, and looks they can use. [ADR-1403](https://github.com/vtium/vtium/blob/main/docs/architecture/platform/ADR-1403-vtium-conf-holds-the-configuration-as-one-flow-from-the-displays-to-the-input-devices-and-vtium-config-draws-it.md) D7 describes the page. The person wants a second display group, work, on VT 2. It should use Evening on the same display and keyboard as console.

## Reading the page

vtium-config opens on the Flow tab. The arrow keys move the highlight from box to box, scrolling the page as needed. A heavy border marks eDP-1 here. Under ROAMING, mice and touchpads follow the active terminal. A dashed branch under each group's keyboard shows where these inputs go while the group is on screen. The count of unused devices covers HDMI-A-1 and the ThinkPad Extra Buttons.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 3 problems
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
 ║ Choose… [Enter] ║  │ in display group console │  │ in no route │
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Space] Pick  [Enter] Open  [a] Add route  [Ctrl+S] Save  [.] More            [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, and the box eDP-1.*

Enter on a display in CONFIGURATION shows which rule matches it and where it goes. Pressing `e` opens that route for editing.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Flow › eDP-1

 DISPLAY eDP-1 · by its connector
   Matched by      connector:pci-0000:00:02.0/eDP-1
   Where it goes   in display group console, every VT

 Press [e] to edit this route.



















────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Back  [e] Revise  [F1] Help  [Ctrl+F] Find  [Ctrl+S] Save                           [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab.*

`d`, or Actions › Read devices again, reads the connected displays and inputs again. Nothing was plugged in or out, so the message row says "Device scan complete. No devices connected or disconnected since the last scan." Reading the devices changes nothing in the document. A device that came would show as a new part in PARTS, and the line would name it.

## Labels

In PARTS, Enter on eDP-1 opens the display's details. The Label field comes first, followed by the ways to match a display. When the person identifies the displays, each shows its own label.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Flow › eDP-1

 DISPLAY PART eDP-1
   Label
             shown on the display when you identify the displays
 CHOOSE WHICH DISPLAYS THIS PART MATCHES from the widest to the narrowest; [Enter] picks one
   ○ All displays   every display, connected now or later
   ● eDP-1          by its connector
   ○ HDMI-A-1       by its connector

















────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Back  [Enter] Label  [F1] Help  [Ctrl+F] Find  [Ctrl+S] Save                        [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, row 6, the blank Label field.*

The person starts to type Laptop panel for eDP-1, then changes their mind. Esc leaves the label as it was.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Flow › eDP-1

 DISPLAY PART eDP-1
   Label     Laptop panel_              Leave blank to remove
             shown on the display when you identify the displays
 CHOOSE WHICH DISPLAYS THIS PART MATCHES from the widest to the narrowest; [Enter] picks one
   ○ All displays   every display, connected now or later
   ● eDP-1          by its connector
   ○ HDMI-A-1       by its connector

















────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Cancel  [Enter] Keep  [Backspace] Delete                                       [Ctrl+C] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, row 6, `Label  Laptop panel_`.*

On the keyboard's card the person types Laptop keys and presses Enter. The label counts as one change. The keyboard's boxes now show Laptop keys above the device's name.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Flow › AT Translated Set 2 keyboard

 INPUT PART AT Translated Set 2 keyboard
   Label     Laptop keys
             shown in vtium-config
 CHOOSE WHICH INPUTS THIS PART MATCHES from the widest to the narrowest; [Enter] picks one
   ○ All keyboards                          every keyboard, connected now or later
   ○ AT Translated Set 2 keyboard           built in
   ○ ThinkPad Extra Buttons                 platform-thinkpad_acpi
   ● AT Translated Set 2 keyboard (by id)   id 0001:0001
   ○ ThinkPad Extra Buttons (by id)         id 17aa:5054














 The label is now “Laptop keys”.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Back  [Enter] Label  [Ctrl+Z] Undo  [F1] Help  [Ctrl+F] Find  [Ctrl+S] Save         [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, row 6, `Label  Laptop keys`.*

## The display group's card

Select a display group in Flow and press Enter to open its card. The card shows which font set and look the displays use. Press Enter on Name to rename the group or Esc to keep its name.

If the text looks too small on a mirrored display, highlight Pixel density (DPI). The card lists the density each display reports. The group shares one grid, so vtium uses the lowest density unless the configuration sets one. For example, a video capture device might report 69 DPI while the laptop panel reports 142 DPI. Press Enter, type `142`, then press Enter again to size text for the panel. At 13 pt the requested height changes from 12 pixels to 26.

The setting stays with the display group when you change looks. Clear the field with Backspace and press Enter to inherit the density from the look, the main settings or the displays, in that order.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 3 problems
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
 [Enter] Set  [e] Revise this route  [Esc] Back  [Ctrl+Z] Undo  [Ctrl+S] Save  [.] More    [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, row 6, `Name  console`.*

On a line with a few choices, the left and right arrows step through them. The card explains the highlighted line below the settings. Login chooses the program each console in this group starts.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 3 problems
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
 [Enter] Set  [e] Revise this route  [Esc] Back  [Ctrl+Z] Undo  [Ctrl+S] Save  [.] More    [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, row 10, `Login  ● Default: /bin/login -p  ○ Other…`.*

Switch on Enter lets a keyboard switch to the group's VT. Here console runs on every VT, so the setting has no effect.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 3 problems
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
 [Enter] Set  [e] Revise this route  [Esc] Back  [Ctrl+Z] Undo  [Ctrl+S] Save  [.] More    [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, row 12, `Switch on Enter  ● off  ○ on`.*

## Revising a route

The console group runs on every VT, so it must give up VT 2 before work can use it. Back on the Flow page the person highlights console and presses `e`. The route moves from CONFIGURATION into NEW ROUTE. Its parts have dashed borders. A check mark in PARTS shows which devices the route includes.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 ┌┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┐         ┏┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┓           ┌┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┐
 ┆ eDP-1            ┆┅┅┅┅┅┅┅┅▶┇ console                      ┇◀┅┅┅┅┅┅┅┅┅┅┆ Laptop keys            ┆
 ┆ by its connector ┆         ┇ look My-Look · every VT      ┇           ┆ AT Translated Set 2 k… ┆
 └┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┘         ┗┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┅┛           └┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┘

 ──────────────────────────────────────────────────────────────────────────────────────────────────
 PARTS
 DISPLAYS
 ╔═════════════════╗  ┌─────────────┐  ┌─────────────┐
 ║ Add display     ║  │ ✓ eDP-1     │  │ HDMI-A-1    │
 ║ Choose… [Enter] ║  │ in no route │  │ in no route │
 ╚═════════════════╝  └─────────────┘  └─────────────┘

 DISPLAY GROUPS
 ╔═══════════════════╗  ┌────────────────────────┐
 ║ Add display group ║  │ Active terminal        │
 ║ Choose… [Enter]   ║  │ the terminal on screen │
 ╚═══════════════════╝  └────────────────────────┘

 INPUTS
 ╔═════════════════╗  ┌──────────────────────────────┐  ┌────────────────────────────┐
 ║ Add input       ║  │ ✓ Laptop keys                │  │ SynPS/2 Synaptics TouchPad │
 ║ Choose… [Enter] ║  │ AT Translated Set 2 keyboard │  │ roaming · built in         │
 ╚═════════════════╝  └──────────────────────────────┘  └────────────────────────────┘

 Change console's route in NEW ROUTE. Press [a] to add it back.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Space] Pick  [Enter] Open  [a] Add route  [Ctrl+S] Save  [.] More            [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, the box console in NEW ROUTE.*

Enter on the display group in NEW ROUTE opens its card. Enter on VTs opens a list. The person moves down to VT 1 and presses Enter.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Flow › NEW ROUTE

 NEW ROUTE'S DISPLAY GROUP · every VT
   Name                           console
   Look                           My-Look
   VTs                            every VT
                               ┌────────────┐
                               │ ● every VT │
                               │ ○ VT 1     │
                               │ ○ VT 2     │
                               │ ○ VT 3     │
                               │ ○ VT 4     │
                               │ ○ VT 5     │
                               │ ○ VT 6     │
                               │ ○ VT 7     │
                               │ ○ VT 8     │
                               │ ○ VT 9     │
                               │ ○ VT 10    │
                               │ ○ VT 11    │
                               │ ○ VT 12    │
                               └────────────┘





────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Pick  [Esc] Back  [Ctrl+F] Search  [Ctrl+Z] Undo  [F1] Help  [Ctrl+S] Save        [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, row 11, `○ VT 1`.*

Esc returns to the page, and `a` adds the revised route back to CONFIGURATION. The two unsaved changes are the keyboard's label and the choice of VT 1 for console.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 2 not saved · 3 problems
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
 ║ Choose… [Enter] ║          ║ new: display-group-1         ║           ║ Choose… [Enter] ║
 ╚═════════════════╝          ╚══════════════════════════════╝           ╚═════════════════╝

 ──────────────────────────────────────────────────────────────────────────────────────────────────
 PARTS
 DISPLAYS
 ╔═════════════════╗  ┌──────────────────────────┐  ┌─────────────┐
 ║ Add display     ║  │ eDP-1                    │  │ HDMI-A-1    │
 ║ Choose… [Enter] ║  │ in display group console │  │ in no route │
 ╚═════════════════╝  └──────────────────────────┘  └─────────────┘
 Added the route of the display group console.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Space] Pick  [Enter] Open  [a] Add route  [Ctrl+S] Save  [.] More            [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, and the box console.*

## A new route

Space on a device in PARTS adds it to NEW ROUTE. The person tries eDP-1 first. A new display group starts on every VT, and eDP-1 already belongs to console on VT 1. The message explains why the two routes would overlap.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 2 not saved · 3 problems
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
 ║ Choose… [Enter] ║          ║ new: display-group-1         ║           ║ Choose… [Enter] ║
 ╚═════════════════╝          ╚══════════════════════════════╝           ╚═════════════════╝

 ──────────────────────────────────────────────────────────────────────────────────────────────────
 PARTS
 DISPLAYS
 ╔═════════════════╗  ┏━━━━━━━━━━━━━━━━━━━━━━━━━━┓  ┌─────────────┐
 ║ Add display     ║  ┃ eDP-1                    ┃  │ HDMI-A-1    │
 ║ Choose… [Enter] ║  ┃ in display group console ┃  │ in no route │
 ╚═════════════════╝  ┗━━━━━━━━━━━━━━━━━━━━━━━━━━┛  └─────────────┘
 eDP-1 is already in display group console on VT 1: one route for each VT.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Space] Pick  [Enter] Open  [a] Add route  [Ctrl+S] Save  [.] More            [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, and the part eDP-1.*

Enter on the display group in NEW ROUTE offers three destinations. The route can have its own display group, follow the active terminal, or send its devices nowhere.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 2 not saved · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Flow › Display group

 ADD A DISPLAY GROUP Where should this route go?
   ○ New display group…   a terminal of its own
   ○ Active terminal      the terminal on screen
   ○ Nowhere              displays off, inputs ignored




















────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Back  [Enter] Choose  [Ctrl+Z] Undo  [F1] Help  [Ctrl+F] Find  [Ctrl+S] Save        [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab.*

New display group… opens a card. On Name the person presses Enter and replaces `display-group-1` with `work`. The Look list offers Evening alongside My-Look and the built-in looks. The person picks Evening.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 2 not saved · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Flow › NEW ROUTE

 NEW ROUTE'S DISPLAY GROUP · every VT
   Name                           work
   Look                           default look
                               ┌────────────────┐
                               │ ● default look │
                               │ ○ My-Look      │
                               │ ○ Evening      │
                               │ ○ vt-console   │
                               │ ○ builtin      │
                               └────────────────┘

 WHAT THIS DISPLAY GROUP DRAWS
   cullet-mono → default look → no display
   Effects: No filter, the built-in vtlook, which changes no color.










────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Pick  [Esc] Back  [Ctrl+F] Search  [Ctrl+Z] Undo  [F1] Help  [Ctrl+S] Save        [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, row 11, `○ Evening`.*

They give work VT 2 in the same way. The card shows the font set and look to use once the person adds a display.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 2 not saved · 3 problems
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

   Press [Space] in PARTS to add a part or [Enter] here to remove the selected part.

 WHAT THIS DISPLAY GROUP DRAWS
   dejavu-sans-mono → Evening → no display
   Effects: the vtlook sepia. The Effects tab shows its filters.










────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Back  [Enter] Set  [Ctrl+Z] Undo  [F1] Help  [Ctrl+F] Find  [Ctrl+S] Save           [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, row 8, `VTs  VT 2`.*

Back on the page, Space on eDP-1 picks the display, and Space on Laptop keys picks the keyboard. NEW ROUTE now says the route is complete and offers a ten-second trial.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 2 not saved · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 NEW ROUTE    This route is complete. Press [a] to add it. Press [p] for a 10 s live trial first.
 ┌┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┐         ┌┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┐           ┌┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┐
 ┆ eDP-1            ┆┄┄┄┄┄┄┄┄►┆ work                         ┆◄┄┄┄┄┄┄┄┄┄┄┆ Laptop keys            ┆
 ┆ by its connector ┆         ┆ look Evening · VT 2          ┆           ┆ AT Translated Set 2 k… ┆
 └┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┘         └┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┘           └┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┘

 ──────────────────────────────────────────────────────────────────────────────────────────────────
 PARTS
 DISPLAYS
 ╔═════════════════╗  ┌──────────────────────────┐  ┌─────────────┐
 ║ Add display     ║  │ ✓ eDP-1                  │  │ HDMI-A-1    │
 ║ Choose… [Enter] ║  │ in display group console │  │ in no route │
 ╚═════════════════╝  └──────────────────────────┘  └─────────────┘

 DISPLAY GROUPS
 ╔═══════════════════╗  ┌────────────────────────┐  ┌───────────────────────┐
 ║ Add display group ║  │ Active terminal        │  │ display-group-1       │
 ║ Choose… [Enter]   ║  │ the terminal on screen │  │ a terminal of its own │
 ╚═══════════════════╝  └────────────────────────┘  └───────────────────────┘

 INPUTS
 ╔═════════════════╗  ┏━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┓  ┌────────────────────────────┐
 ║ Add input       ║  ┃ ✓ Laptop keys                ┃  │ SynPS/2 Synaptics TouchPad │
 ║ Choose… [Enter] ║  ┃ AT Translated Set 2 keyboard ┃  │ roaming · built in         │
 ╚═════════════════╝  ┗━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┛  └────────────────────────────┘
 Picked the AT Translated Set 2 keyboard. Press [a] to add.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Space] Pick  [Enter] Open  [a] Add route  [Ctrl+S] Save  [.] More            [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, and the part Laptop keys.*

Pressing `a` adds the route. CONFIGURATION now shows console on VT 1 and work on VT 2, sharing the display and keyboard. The new route counts as the third change. Once the new configuration takes effect, Ctrl+Alt+F1 and Ctrl+Alt+F2 switch between them.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 3 not saved · 3 problems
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
 ║ Choose… [Enter] ║          ║ new: display-group-1         ║           ║ Choose… [Enter] ║
 ╚═════════════════╝          ╚══════════════════════════════╝           ╚═════════════════╝
 Added the route of the display group work.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Space] Pick  [Enter] Open  [a] Add route  [Ctrl+S] Save  [.] More            [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, and the box work.*

### Other ways to choose a part

In NEW ROUTE, Enter on Display lists All displays first, then the ways to match a display.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 3 not saved · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Flow › Display

 ADD A DISPLAY Which displays should this route include?
   ○ All displays    every display, connected now or later
   OR CHOOSE BY
   ○ This display    one display by its EDID, on any port
   ○ Connector       the display on one connector, such as HDMI-A-1
   ○ Hub port        the display on one port of a DisplayPort hub
   ○ Graphics card   every display on one graphics card

















────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Back  [Enter] Choose  [Ctrl+Z] Undo  [F1] Help  [Ctrl+F] Find  [Ctrl+S] Save        [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, row 6, `○ All displays`.*

Each choice lists values from the connected devices, followed by Other…. The panel on this laptop gives no EDID, so This display offers only Other….

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 3 not saved · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Flow › Display

 ADD A DISPLAY Which displays should this route include?
   ○ All displays    every display, connected now or later
   OR CHOOSE BY
   ○ This display    each display lists what matches it now
                   ┌──────────┐
                   │ ○ Other… │
                   └──────────┘
















 No connected device gives a value. Press [Enter] on Other… to type one.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Pick  [Esc] Back  [Enter] Choose  [Ctrl+Z] Undo  [Ctrl+S] Save  [.] More          [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab.*

The person picks Other… and starts typing the EDID. Enter keeps a complete value. Here the person presses Esc to cancel.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 3 not saved · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Flow › Display

 ADD A DISPLAY Which displays should this route include?
   ○ All displays    every display, connected now or later
   OR CHOOSE BY
   ○ This display    edid:BOE:_
   ○ Connector       the display on one connector, such as HDMI-A-1
   ○ Hub port        the display on one port of a DisplayPort hub
   ○ Graphics card   every display on one graphics card

















────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Cancel  [Enter] Keep  [Backspace] Delete                                       [Ctrl+C] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, row 8, `○ This display  edid:BOE:_`.*

Enter on Input offers No input, All keyboards, All mice and touchpads, and All input devices. The choices below match individual devices or groups of devices.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 3 not saved · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Flow › Input

 ADD AN INPUT Which input devices should this route include?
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
 [Esc] Back  [Enter] Choose  [Ctrl+Z] Undo  [F1] Help  [Ctrl+F] Find  [Ctrl+S] Save        [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, row 6, `○ No input`.*

USB port lists the paths of devices on this machine. Here the keyboard and touchpad are built in.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 3 not saved · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Flow › Input

 ADD AN INPUT Which input devices should this route include?
   ○ No input                 display only, no keyboard or mouse
   ○ All keyboards            every keyboard, connected now or later
   ○ All mice and touchpads   mice, touchpads, trackballs
   ○ All input devices        keyboards, pointers and every other input
   OR CHOOSE BY
   ○ USB port                 each port lists what is plugged into it now
                            ┌──────────────────────────────────┐
                            │ ○ path:platform-i8042-serio-0    │
                            │     AT Translated Set 2 keyboard │
                            │ ○ path:platform-i8042-serio-1    │
                            │     SynPS/2 Synaptics TouchPad   │
                            │ ○ path:platform-thinkpad_acpi    │
                            │     ThinkPad Extra Buttons       │
                            │ ○ path:LNXPWRBN/button/input0    │
                            │     Power Button                 │
                            │ ○ Other…                         │
                            └──────────────────────────────────┘






────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Pick  [Esc] Back  [Enter] Choose  [Ctrl+Z] Undo  [Ctrl+S] Save  [.] More          [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab.*

## The other inputs

The last input box in PARTS collects devices that are neither keyboards nor pointers. Enter on `1 other input` shows the power button and whether a rule matches it.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 3 not saved · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Flow › other inputs

 OTHER INPUTS none goes to a terminal: none is a keyboard or a pointer
   Power Button    no rule matches this input






















────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Back  [Ctrl+Z] Undo  [F1] Help  [Ctrl+F] Find  [Ctrl+S] Save                        [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab.*

## Saving the two routes

Ctrl+S opens Save's review. It lists the changes to console and work, the routing rules, and the labels. The font problems from the previous chapter still appear below those changes.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 3 not saved · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
┌ Save to /etc/vtium/vtium.conf ──────────────────────────────────────────────────────────────── × ┐
│  What saving changes:                                                                            │
│    Display group console sets vt to 1.                                                           │
│    Display group work is new.                                                                    │
│    Display group work uses Evening.                                                              │
│    The section [rules] changes.                                                                  │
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

The person checks the missing font and the two warnings, then presses Ctrl+S again to save. The message reads `Saved /etc/vtium/vtium.conf: 3 changes. History keeps the old file. [F1] More`. Save offers to restart vtium when a change needs a restart.

### When a save would leave nobody typing

A complete route connects a display and a keyboard to the same display group. If no such route remains, Save warns that nobody at the machine may be able to type into vtium after a restart. The person can return to Flow and fix the route before saving.

### A page from another machine

On the lab machine, each of three displays has its own display group and takes input from the keyboards on one USB port. This screen comes from the Flow tab's `example-stations-100x30` baseline.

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
 ║ Choose… [Enter] ║          ║ new: display-group-1         ║           ║ Choose… [Enter] ║
 ╚═════════════════╝          ╚══════════════════════════════╝           ╚═════════════════╝

 ──────────────────────────────────────────────────────────────────────────────────────────────────
 PARTS
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Space] Pick  [Enter] Open  [a] Add route  [Ctrl+S] Save  [.] More            [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab, and the box DP-1.*

The save at 11:30 keeps both routes on eDP-1 and the label Laptop keys. The console group uses My-Look on VT 1, and work uses Evening on VT 2. History lists four snapshots. The top row reads `padnoir · 3 problems`.
