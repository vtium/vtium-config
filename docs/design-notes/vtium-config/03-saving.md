# Saving, and what Save shows

Where this chapter starts: vtium-config has quit, and padnoir holds one change not saved, `font-size = 11` in My-Look: `padnoir ● 1 not saved · 4 problems`. The console draws 10 pt, and History is empty.

## Coming back to the change

When vtium-config quit, it said in one line where the change waits: `vtium-config: padnoir has 1 change that is not saved. Run vtium config tui to open padnoir again.` padnoir is a draft, vtium-config's own copy of vtium.conf under `~/.config/vtium/drafts/`. Every change goes into the draft at once, so nothing was lost when vtium-config quit.

The person runs `vtium config tui` again. vtium-config opens padnoir on the Flow tab, and the top row still counts one change not saved.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 4 problems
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
 ╔══════════════════════╗  ┌──────────────────────────┐  ┌─────────────┐
 ║ Display              ║  │ eDP-1                    │  │ HDMI-A-1    │
 ║ Add display… [Enter] ║  │ in display group console │  │ in no route │
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Space] Pick  [Enter] Open  [a] Add route  [Ctrl+S] Save  [.] More            [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab.*

Alt+F opens File. Undo has nothing to undo, although padnoir holds a change. vtium-config keeps the undo history only while it runs, and each start begins with an empty one. Between two runs, the command line can edit the same draft with `vtium config set` or `vtium config edit`, and an older history would then undo onto text it never saw. Revert to saved… still drops every change since the last save. [ADR-1403](../../architecture/platform/ADR-1403-vtium-conf-holds-the-configuration-as-one-flow-from-the-displays-to-the-input-devices-and-vtium-config-draws-it.md) D11 sets both rules.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 4 problems
┌──────────────────────────────────┐────────────────────────────────────────────────────────────────
│ New…                             │rds that the rules don't identify go to the active terminal
│ Open                           › │Y GROUPS                             INPUTS
├──────────────────────────────────┤─────────────────────────┐           ┌────────────────────────┐
│ Undo · nothing to undo  Ctrl+Z   │ole                      │◄─┬────────│ AT Translated Set 2 k… │
│ Redo · nothing to redo  Ctrl+Y   │ My-Look · every VT      │  ┆        │ id 0001:0001           │
├──────────────────────────────────┤─────────────────────────┘  ┆        └────────────────────────┘
│ Save…                   Ctrl+S   │                            └┄┄┄┄┄┄┄┄roaming inputs
│ Show changes                     │
│ Problems                 Alt+P   │┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┐           ┌────────────────────────┐
│ Edit as text…                    │ve terminal              ┆◄┄┄┄┄┄┄┄┄┄┄│ All mice and touchpads │
├──────────────────────────────────┤terminal on screen       ┆           │ mice, touchpads, trac… │
│ Revert to saved…                 │┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┘           └────────────────────────┘
│ History                        › │route yet.
├──────────────────────────────────┤───────────────────────────────────────────────────────────────
│ Quit                         q   │nd a display. Press [a] to add the route.
└──────────────────────────────────┘═════════════════════════╗           ╔═════════════════╗
 ║ Display         ║          ║ Display group                ║           ║ Input           ║
 ║ Choose… [Enter] ║          ║ new: display-group-1         ║           ║ Choose… [Enter] ║
 ╚═════════════════╝          ╚══════════════════════════════╝           ╚═════════════════╝

 ──────────────────────────────────────────────────────────────────────────────────────────────────
 PARTS
 DISPLAYS
 ╔══════════════════════╗  ┌──────────────────────────┐  ┌─────────────┐
 ║ Display              ║  │ eDP-1                    │  │ HDMI-A-1    │
 ║ Add display… [Enter] ║  │ in display group console │  │ in no route │
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Close  [Enter] Pick                                                     [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. In the menu, each item's letter is marked: N, O, S, c, P, E, R, H and Q. Undo and Redo are greyed out, so their letters are not marked. Highlighted: the Flow tab.*

## Show changes

File › Show changes, or its letter `c`, shows the document's changes against `/etc/vtium/vtium.conf`, as git's diff shows them. Each hunk names the part of the file it is in and gives its line numbers with a little context. A removed line starts with `-` and is red, and an added line starts with `+` and is green. The font sets and active fonts the document changes follow the hunks, and padnoir changes none. A click on "1 not saved" in the top row opens the same screen.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Changes not saved  against /etc/vtium/vtium.conf                 ✓ Changes only    Whole file

 @@ [look My-Look]
     2  [look My-Look]
     3  font-name = cullet-mono
   4 -font-size = 10
   4 +font-size = 11
     5  palette = vga

 Fonts unchanged
















────────────────────────────────────────────────────────────────────────────────────────────────────
 [w] Whole file  [e] Edit as text  [Esc] Back  [Ctrl+S] Save                               [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab. In color, line 4's `-` row is red and its `+` row green.*

`w`, or a click on the pair at the top right, switches to the whole file, with each changed line still marked. A `!` before a line number marks a line the check complains about. The check says that the font set cullet-mono needs Symbols Nerd Font Mono, and it names vtium.conf with no line, so that problem is placed on line 1. The arrows, PgUp and PgDn scroll the file.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 padnoir's vtium.conf  as it will be saved                          Changes only  ✓ Whole file

!    1  version = 1
     2  [look My-Look]
     3  font-name = cullet-mono
   4 -font-size = 10
   4 +font-size = 11
     5  palette = vga
     6  [display-group console]
     7  look = My-Look
     8  [rules]
     9  display connector:pci-0000:00:02.0/eDP-1 -> console
    10  input id:0001:0001 -> console
    11  input class:mouse -> roaming
    12  input class:touchpad -> roaming
    13  input class:touchscreen -> roaming
    14  input class:trackball -> roaming
    15  input class:pointingstick -> roaming








────────────────────────────────────────────────────────────────────────────────────────────────────
 [w] Changes only  [e] Edit as text  [Esc] Back  [Ctrl+S] Save                             [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab. In color, line 4's `-` row is red and its `+` row green.*

## Save's review

Ctrl+S opens Save's review over the tab, and so do File › Save… and a click on `[Ctrl+S] Save`. Its title names the file that Save writes. The review shows exactly what saving changes: the lines of vtium.conf with their context, and the fonts the save activates or deactivates, here `fonts unchanged`. Then come the problems the check reports, each beside the place it comes from: a font set's file and line, vtium.conf, or the Fonts tab. The four problems are warnings, so saving still works with them. The line under them names Alt+P, which opens the Problems screen from a tab. The review also says when the change takes effect: each running vtium reloads the new vtium.conf once Save has written it, and vtium-config asks about a restart before it saves only where a change needs one.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
┌ Save to /etc/vtium/vtium.conf ──────────────────────────────────────────────────────────────── × ┐
│  1 change · fonts unchanged                                                                      │
│                                                                                                  │
│  A font set names a font that this machine lacks:                                                │
│    Symbols Nerd Font Mono, in the font set cullet-mono                                           │
│  [Enter] Save anyway · [f] Go to the font set · [Esc] Cancel                                     │
│  If you save anyway, vtium draws the text from the set's other fonts.                            │
│                                                                                                  │
│  @@ [look My-Look]                                                                               │
│      2  [look My-Look]                                                                           │
│      3  font-name = cullet-mono                                                                  │
│      4 -font-size = 10                                                                           │
│      4 +font-size = 11                                                                           │
│      5  palette = vga                                                                            │
│                                                                                                  │
│  3 warnings: you can save with them, or fix them first.                                          │
│    cullet-mono.vtfrit line 1  The font /usr/share/fonts/misc/ter-u16n.otb is not active, so vti… │
│    Fonts                      1 font that the configuration uses is not active                   │
│    Fonts                      You cannot activate NotoColorEmoji.ttf. The font fails the trust … │
│  [Esc] goes back, and [Alt+P] there lists the problems to fix.                                   │
│                                                                                                  │
│  vtium on each VT reloads the new vtium.conf.                                                    │
│  Before the install, vtium-config offers a restart where a change needs one.                     │
│  sudo asks for your password once.                                                               │
│                                                                                                  │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Ctrl+S] Save  [w] Whole file  [Esc] Cancel  [f] Go to the font set  [F1] Help  [.] More  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab. In color, line 4's `-` row is red and its `+` row green.*

Esc goes back and changes nothing. Ctrl+S again, Enter or a click on Save saves through the same steps as `vtium config install`: the check, the install bundle built from the draft, and `sudo vtium-config apply` with the bundle's folder. The root side checks the file again before it writes it.

Before sudo runs, vtium-config reads where vtium runs with `vtium console status`, as the person, and changes nothing yet. vtium's key table gives each key a class that says when a change to it takes effect. `font-size` takes effect in place: a reload applies it at once, and the sessions, their screens and their scrollback keep running. The vtium on VT 1 can reload, so Save asks nothing here. [ADR-1406](../../architecture/platform/ADR-1406-vtium-reloads-its-configuration-without-ending-a-session-on-sighup-and-on-the-control-socket-s-reload-request.md) D3 sets the classes.

Save asks whether to restart vtium only where a restart is what applies the change. That is a changed key that waits for a restart, such as `display-wait` or a change to the heads, or a VT whose vtium is too old to reload. The question is a screen of the TUI, and it names those keys and VTs. A yes restarts vtium there once the new file is written. A restart keeps each session running, because systemd holds its terminal open while vtium starts again, but each screen loses its scrollback. A no leaves what waits for vtium's next start. Either way, each vtium that can reload reloads the new file. [Chapter 6](06-flow.md) meets the question when the person adds a head on VT 2.

The person presses Ctrl+S again. Before the privileged step writes the file, it tries it on the vtium on VT 1, where the TUI runs. That vtium applies the new file at once and shows a count of 10 s on its displays, and Save's screen counts with it. `k` keeps the new file, and the step writes it. Any other key, or none, goes back to the file that ran: nothing is written, and the document keeps its changes. Had the trial's VT not been on screen, Save's screen would have said which VT to switch to, and Esc would have ended the trial. Once the file is written, the privileged step asks the vtium on each VT to reload it, as root, over the VT's control socket. Where Save asked about a restart, the install bundle records the answer, as it records a yes to Save anyway, and the privileged step restarts vtium itself. So sudo asks for the password once, and only then. The TUI keeps its screen: it steps aside to the shell only while sudo asks for the password, and comes back as soon as the password is in. What the step prints never shows on the terminal. A font of the person's own that the document installs as a system font travels in the same bundle, and the privileged step copies it before the other files, so the same sudo installs it too.

Save's last screen says what the save did: the file it saved, that `k` kept the trial on VT 1, and that VT 1 reloaded it, its sessions still running. A key that waits for each console's next session, such as `login`, or for a restart would get a line of its own under VT 1's. After a save that installs fonts of the person's own, a line under the first counts them and says how many it activated. Had a vtium refused the reload, or had systemctl failed, or had `vtium console` refused a VT, the screen would say so and what to do. `[o]` shows everything the step printed.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
┌ Save to /etc/vtium/vtium.conf ──────────────────────────────────────────────────────────────── × ┐
│  Saved /etc/vtium/vtium.conf: 1 change.                                                          │
│  vtium on VT 1 keeps the new configuration, because a person pressed [k] at the machine.         │
│  VT 1 reloaded the new file. The sessions there stay open.                                       │
│  History keeps the file this save replaced.                                                      │
│                                                                                                  │
│  [o] shows everything the save printed.                                                          │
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
│                                                                                                  │
│                                                                                                  │
│                                                                                                  │
│                                                                                                  │
│                                                                                                  │
│                                                                                                  │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Done  [o] Output  [F1] Help  [Ctrl+F] Find                                        [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab.*

Enter goes back to the tab. The top row has lost its ●, and the message row says what the save did: `Saved /etc/vtium/vtium.conf: 1 change. History keeps the old file.` F1 shows the message in full.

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
 ║ Choose… [Enter] ║          ║ new: display-group-1         ║           ║ Choose… [Enter] ║
 ╚═════════════════╝          ╚══════════════════════════════╝           ╚═════════════════╝

 ──────────────────────────────────────────────────────────────────────────────────────────────────
 PARTS
 DISPLAYS
 ╔══════════════════════╗  ┌──────────────────────────┐  ┌─────────────┐
 ║ Display              ║  │ eDP-1                    │  │ HDMI-A-1    │
 Saved /etc/vtium/vtium.conf: 1 change. History keeps the old file. [F1] More
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Space] Pick  [Enter] Open  [a] Add route  [Ctrl+S] Save  [.] More            [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Flow tab.*

The console draws Cullet Mono at 11 pt now, and the screen and its scrollback are as they were before the save.

## Nothing to save

With nothing changed since the save, File's items that act on changes are greyed out, each with its reason. Ctrl+S says `Nothing to save.` on the message row. Undo has nothing to undo either, because this run made no change: the change came from the run of [chapter 2](02-font-and-size.md). A change made in the same run stays in the undo history after a save, as [chapter 4](04-changed-on-disk.md) shows.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
┌──────────────────────────────────────────────┐────────────────────────────────────────────────────
│ New…                                         │ rules don't identify go to the active terminal
│ Open                                       › │                         INPUTS
├──────────────────────────────────────────────┤─────────────┐           ┌────────────────────────┐
│ Undo · nothing to undo              Ctrl+Z   │             │◄─┬────────│ AT Translated Set 2 k… │
│ Redo · nothing to redo              Ctrl+Y   │very VT      │  ┆        │ id 0001:0001           │
├──────────────────────────────────────────────┤─────────────┘  ┆        └────────────────────────┘
│ Save… · nothing to save             Ctrl+S   │                └┄┄┄┄┄┄┄┄roaming inputs
│ Show changes · none                          │
│ Problems                             Alt+P   │┄┄┄┄┄┄┄┄┄┄┄┄┄┐           ┌────────────────────────┐
│ Edit as text…                                │             ┆◄┄┄┄┄┄┄┄┄┄┄│ All mice and touchpads │
├──────────────────────────────────────────────┤screen       ┆           │ mice, touchpads, trac… │
│ Revert to saved… · nothing to drop           │┄┄┄┄┄┄┄┄┄┄┄┄┄┘           └────────────────────────┘
│ History                                    › │
├──────────────────────────────────────────────┤───────────────────────────────────────────────────
│ Quit                                     q   │. Press [a] to add the route.
└──────────────────────────────────────────────┘═════════════╗           ╔═════════════════╗
 ║ Display         ║          ║ Display group                ║           ║ Input           ║
 ║ Choose… [Enter] ║          ║ new: display-group-1         ║           ║ Choose… [Enter] ║
 ╚═════════════════╝          ╚══════════════════════════════╝           ╚═════════════════╝

 ──────────────────────────────────────────────────────────────────────────────────────────────────
 PARTS
 DISPLAYS
 ╔══════════════════════╗  ┌──────────────────────────┐  ┌─────────────┐
 ║ Display              ║  │ eDP-1                    │  │ HDMI-A-1    │
 ║ Add display… [Enter] ║  │ in display group console │  │ in no route │
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Close  [Enter] Pick                                                     [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H, and in the menu the letters N, O, P, E, H and Q. The greyed items' letters are not marked. Highlighted: the Flow tab.*

Where it leaves you: the save of 2026-11-28 at 09:40 wrote `font-size = 11` into `/etc/vtium/vtium.conf`, and the console draws 11 pt: `padnoir · 4 problems`. History holds one version, the file of 2026-11-12 08:53 that the save replaced. History lists each version by when a save replaced it, so this one reads 2026-11-28 09:40.
