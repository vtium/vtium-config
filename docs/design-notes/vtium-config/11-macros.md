# The macro player and live runs

Where this chapter starts: the save of 2026-11-28 at 12:10 activates Terminus: `padnoir · 2 problems`. My-Look draws at 12 pt, and History lists five versions.

A macro is a short text file of keys that vtium-config's player plays on the TUI, as a person would press them. Its steps are a subset of the tape format of VHS, a program that records terminal sessions, so its keys read as their names: `Enter`, `Ctrl+S`, `Alt+L`. `Click "LABEL"` acts on what the screen labels so, through the keys a person would press. A macro acts, and `Expect At` makes sure of its place: the step names where the TUI should rest, and the macro stops when the TUI rests anywhere else. vtium-config's acceptance test cases, in `crates/vtium-config/tests/acceptance/`, check what it gives a person. Each case takes a person's steps, then reads the screen, a field, the configuration or a command's exit status. A macro plays on a scratch copy unless the run is live. [ADR-1208](../../architecture/font/ADR-1208-vtium-config-s-tui-plays-macros-short-scripts-of-keys-and-checks-in-a-subset-of-vhs-s-tape-format-on-a-scratch-copy-unless-a-live-run-is-asked-for-and-allowed.md) decides the format and the player.

12 pt has turned out larger than the person wants for a whole day, so they settle on 11 pt again. This time they write the steps down as a macro, so the same change can be played on travel, or on another machine.

## The macro

The macro is a file, `cullet-11.vtmacro`. Its first step, `Set Live`, asks for a live run, which changes the real configuration.

```text
# Make My-Look draw Cullet Mono at 11 pt, and save it.
# Run it with: vtium config tui --macro cullet-11.vtmacro --live
Set Live
Alt+L
Expect At looks
Click "My-Look"
Enter
Click "Size"
Enter
Up
Enter
Expect At looks.look
Escape
Ctrl+S
Ctrl+S
Expect At any.save.done
```

*Marks: none. The macro file.*

`Click "My-Look"` highlights the look in the list, and Enter opens its card. `Click "Size"` moves to the Size line, and Enter opens its list of sizes. A click cannot reach an item inside an open list box, so `Up` moves from 12 pt to 11 pt, and Enter picks it. `Expect At looks` makes sure the TUI rests on the Looks tab's list, by a node of ADR-1403's tree of screens. `Expect At looks.look` makes sure the list box has closed on the card. The card has no Save of its own, so Escape goes back to the list. The first Ctrl+S opens Save's review, and the second saves. `Expect At any.save.done` makes sure the macro ends on Save's last screen.

A key step takes any Ctrl or Alt chord, and every other key, Esc included. `Ctrl` and `Alt` mean the left-hand key. A macro can name the side outright: `RCtrl+S` presses the right-hand Ctrl, and `LCtrl`, `LAlt`, `RAlt`, `LShift` and `RShift` work the same way. A terminal sends the same bytes for a chord from either side, so the side matters only where an input path can tell the sides apart. A chord holds each modifier once, so `RCtrl+Ctrl+S` does not parse.

A live run needs two things: the command line names `--live`, and the macro's first step is `Set Live`. So a macro written for the docs never runs live by accident. With only one of them, vtium-config refuses before the first step and says which is missing, and exits with status 1. The person runs the macro without `--live` first:

```text
user@padnoir:~$ vtium config tui --macro cullet-11.vtmacro
vtium-config: cullet-11.vtmacro asks for a live run with Set Live, but --live is missing.
user@padnoir:~$ _
```

*Marks: none. The shell, after vtium-config refused the run.*

## A rehearsal on a scratch copy

The person copies the macro to `cullet-11-rehearse.vtmacro` without its `Set Live` line, and plays it with `vtium config tui --macro cullet-11-rehearse.vtmacro`. The player plays on a scratch copy, a copy of the open configuration in a folder that goes when the TUI leaves. It pauses 100 milliseconds between keys, so the person can follow, and any key from the terminal stops it. The top row says "scratch copy" while it plays.

On a scratch copy, Save shows its review and then runs nothing. Save counts the scratch copy as saved, and its last screen says so. The TUI stays open where the macro ended, and the message row says "cullet-11-rehearse.vtmacro ended after line 15: every step passed." Here the person has pressed Enter on Save's last screen, then F1 on Save's message, which says what a real Save would have run.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help padnoir · scratch copy · 2 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 ┌ The message in full ─────────────────────────────────────────────────────────────────────── × ┐e
 │ On a scratch copy, Save changes nothing. It would run sudo vtium-config apply, saving padnoir │
 │ to /etc/vtium/vtium.conf, which would change /etc/vtium/vtium.conf.                           │
 └───────────────────────────────────────────────────────────────────────────────────────────────┘
   broken                         │ Color scheme   vga
   cullet-mono                    │ vtlook         No filter
   latin1                         │ Pointer theme  vtium's own pictures, from vtium.conf
   minspec-16                     │ Fonts          ○ 3 fonts not active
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
 Saved the scratch copy: 1 change. /etc/vtium/vtium.conf is unchanged. [F1] More                    
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Close  [Ctrl+Z] Undo  [Ctrl+Y] Redo  [Ctrl+F] Find                             [Ctrl+C] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab. The machine that drew this screen starts with Terminus not active, so its counts differ from padnoir's after chapter 10.*

The message row says "Saved the scratch copy: 1 change. /etc/vtium/vtium.conf is unchanged.", and F1 names the command a real Save would have run. On a scratch copy the console's check runs on the copy's own drafts, once the person pauses and again when Save saves, so a draft the check refuses is not saved there either.

Quitting throws the scratch copy away and asks nothing, since nothing of the person's is lost.

### When a step fails

Had the person typed `Expect At looks` after picking the size, the step would fail, because the TUI rests on the card, `looks.look`. The macro stops there and the TUI stays open. The message row names the file, the line and what the step expected, and ends with "[F1] says more." F1 opens the rest of the failure report, with the screen as it was. The report also gives the keys from the start, written as a macro, so pasting them into a file reaches the same screen. `--macro-debug DIR` also writes the screen after every step into a folder of its own, which must not exist yet.

## Playing without a terminal

`--macro -` reads the steps from standard input, so a macro can come from a test harness on another machine. With no terminal at all, as under ssh with no terminal on the far side, the player plays headless on a screen of 100×30 cells. It prints each step's line and its result, and the failure report at a failure. It exits with status 0 when every step passed, and 1 when a step failed or the run was refused. A macro that does not parse, or a wrong option, exits with 2. Here is the failing rehearsal, played headless with `ssh padnoir vtium config tui --macro cullet-11-rehearse.vtmacro`:

```text
cullet-11-rehearse.vtmacro:3: Alt+L: ok
cullet-11-rehearse.vtmacro:4: Expect At looks: ok
cullet-11-rehearse.vtmacro:5: Click "My-Look": ok
cullet-11-rehearse.vtmacro:6: Enter: ok
cullet-11-rehearse.vtmacro:7: Click "Size": ok
cullet-11-rehearse.vtmacro:8: Enter: ok
cullet-11-rehearse.vtmacro:9: Up: ok
cullet-11-rehearse.vtmacro:10: Enter: ok
cullet-11-rehearse.vtmacro:11: Expect At looks: the TUI is at looks.look.
Keys from the start: Alt+L Enter Down Down Enter Up Enter
The screen:
 File ▾  Actions ▾ │ Fonts Effects Looks Flow Settings Help  scratch copy ● 1 not saved · 2 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 My-Look                                                   The display group console uses this look

   Name           My-Look
   Font set       cullet-mono
   Size           11 pt                                                                       ◂ ▸
   Color scheme   vga
   vtlook         No filter
   Pointer theme  vtium's own pictures, from vtium.conf

 Save applies a new size to the consoles at once.

 Fonts by role                                                     1 font not active · [A] Activate
   Text           Cullet Mono                                    ● active
   Text           /usr/share/fonts/misc/ter-u16n.otb             ○ not active  [A] activates it
   Text           /usr/local/share/fonts/NotoColorEmoji.ttf      ○ not active · fails trust  [Ente…
   Text           Symbols Nerd Font Mono                         ✗ missing  [Enter] says why










────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Choose  [Esc] Back, keep changes  [A] Activate  [f] Fix  [u] Use  [.] More        [q] Quit
```

*Marks: none. The output of headless play, which exits with status 1. The screen in the report is drawn with Terminus not active, as on the machine that drew this chapter's screens.*

The keys from the start show what each `Click` pressed: none for My-Look, which the list already highlighted, and Down Down for Size.

## The live run

A live run starts only from a saved configuration, so its Save installs only what the macro changed. padnoir has no change not saved, and the person runs `vtium config tui --macro cullet-11.vtmacro --live`. While the run plays, the top row shows LIVE after the configuration's name, in the attention color. At line 14, Ctrl+S opens Save's review, the same review as in [chapter 3](03-saving.md).

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
┌ Save to /etc/vtium/vtium.conf ──────────────────────────────────────────────────────────────── × ┐
│  1 change · fonts unchanged                                                                      │
│                                                                                                  │
│  A font required by a font set is missing:                                                       │
│    Symbols Nerd Font Mono, in the font set cullet-mono                                           │
│  [Enter] Save anyway · [f] Go to the font set · [Esc] Cancel                                     │
│  If you save anyway, vtium draws the text from the set's other fonts.                            │
│                                                                                                  │
│  @@ [look My-Look]                                                                               │
│      3  [look My-Look]                                                                           │
│      4  font-name = cullet-mono                                                                  │
│      5 -font-size = 12                                                                           │
│      5 +font-size = 11                                                                           │
│      6  palette = vga                                                                            │
│                                                                                                  │
│  3 warnings: you can save with them, or fix them first.                                          │
│    cullet-mono.vtfrit line 1  The font /usr/share/fonts/misc/ter-u16n.otb is not active. vtium … │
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

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab. The machine that drew this screen plays the run on a configuration in memory, and its top row leaves LIVE out. A real live run's top row also shows LIVE. It starts with Terminus not active, so it lists four warnings where padnoir lists two.*

Ctrl+S at line 15 saves. A size takes effect in place, so Save asks nothing about a restart, as in [chapter 3](03-saving.md). A live run runs the real commands, and it changes nothing about privilege. sudo asks for the password as it always does, and the player waits while sudo reads the terminal. Before vtium-config runs a real command, it logs one line that names the macro, the step's line and the command. Here the line for the install starts "live macro cullet-11.vtmacro line 15 runs:", followed by the sudo command with the folder of the install bundle. The line goes to the system journal, where sudo writes its own line for the same command. On a machine with no journal it goes to standard error. vtium-config never runs a command it could not log.

`Expect At any.save.done` at line 16 passes: the macro ends on Save's last screen, which says that VT 1 reloaded the new file and that its sessions keep running. Enter there goes back to the Looks tab, My-Look at 11 pt.

### Who may run live

Any user may play a live macro. An administrator can turn live runs off for the whole machine with the line `no-allow-macro-live` at the top of `/etc/vtium/vtium.conf`. vtium-config reads that key only from the installed file, under its owner and mode check, so a person who cannot write the file cannot lift the lock. Had padnoir's file turned live runs off, the run would stop before its first step:

```text
user@padnoir:~$ vtium config tui --macro cullet-11.vtmacro --live
vtium-config: live macro runs are off on this machine: allow-macro-live is off in /etc/vtium/vtium.conf.
user@padnoir:~$ _
```

*Marks: none. The shell, after vtium-config refused a live run.*

Where it leaves you: the live run's save of 2026-11-28 at 12:21 sets My-Look back to 11 pt: `padnoir · 2 problems`. The console draws Cullet Mono at 11 pt now, since the save's reload applied the size. That was the change the person first set out to make, and History lists six versions, the newest the file that the save of 12:21 replaced.
