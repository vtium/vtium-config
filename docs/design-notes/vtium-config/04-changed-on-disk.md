# When the file changed on disk

Where this chapter starts: the save of 2026-11-28 at 09:40 wrote `font-size = 11` into `/etc/vtium/vtium.conf`, and the console draws 11 pt: `padnoir · 3 problems`. History holds one version, the file of 2026-11-12 08:53, which reads 09:40, when the save replaced it.

## Two changes at once

vtium-config is still open. At 10:05, in a shell on another VT, the person runs `sudoedit /etc/vtium/vtium.conf` and adds the line `osd = full` under `version = 1`. With it, vtium shows a line across the top of the screen after each console switch, naming the console. That edit happens outside vtium-config, and padnoir knows nothing of it yet.

Back in vtium-config, 11 pt still looks small. On the Looks tab, the person opens My-Look's card with Enter and picks 12 pt in the Size line's list box. The top row counts one change not saved, and Ctrl+S opens Save.

## The review shows the other change

Save reads the installed file again before it shows anything, and that file is no longer the one padnoir was made from. Every editor meets this case, a file changed on disk while someone edited it. Save asks nothing about it, and writes what vtium-config shows. The file on disk becomes the base of the review, as one step of the undo history, so the review says what saving changes in root's file. padnoir has no `osd` line, so the review's first line says that the setting osd goes back to its default. The second says that My-Look uses Cullet Mono at 12 pt. The top row counts two changes: the size, and the step that took root's file as the base. Rule 3 of [the UI spec's rules for every screen](ui-spec/every-screen.md) replaces the choices that [ADR-1403](../../architecture/platform/ADR-1403-vtium-conf-holds-the-configuration-as-one-flow-from-the-displays-to-the-input-devices-and-vtium-config-draws-it.md) D8 set for this case.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 2 not saved · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
┌ Save to /etc/vtium/vtium.conf ──────────────────────────────────────────────────────────────── × ┐
│  What saving changes:                                                                            │
│    The setting osd goes back to its default.                                                     │
│    The look My-Look uses Cullet Mono at 12 pt.                                                   │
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
│  Save runs sudo vtium-config apply, and sudo asks for your password once.                        │
│                                                                                                  │
│                                                                                                  │
│                                                                                                  │
│                                                                                                  │
│                                                                                                  │
│                                                                                                  │
│                                                                                                  │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Ctrl+S] Save  [w] Whole file  [Esc] Cancel  [f] Go to the font set  [F1] Help  [.] More  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab.*

The review lists the three problems that the top row counts, because it shows what the check found in the file that Save writes. Saving takes root's line out, and History keeps root's file, so the person can restore that file after the save.

Ctrl+S saves through sudo, as in [chapter 3](03-saving.md). Had the file on disk changed again after the review showed it, Save would install nothing and open the review again over what it installs now. Both changes take effect in place, so Save asks nothing about a restart. The vtium on VT 1 reloads the new file and draws 12 pt. Nothing watches the file, so vtium never read root's `osd = full`, and the new file no longer holds it.

The undo history survives the save, so File's first step still names the step that took root's file as the base: `Undo Overwrite`. History keeps each file that a save replaced, listed by when the save replaced it. This save replaced root's file, so History lists that file at 10:20 as the newest snapshot, above the file of 2026-11-12 at 09:40. The file saved at 09:40 is not in it, because root's edit replaced that one outside vtium-config.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 3 problems
┌──────────────────────────────────────────────┐────────────────────────────────────────────────────
│ New…                                         │
│ Open                                       › │
├──────────────────────────────────────────────┤
│ Undo Overwrite                      Ctrl+Z   │
│ Redo · nothing to redo              Ctrl+Y   │
├──────────────────────────────────────────────┤
│ Save…                               Ctrl+S   │
│ Show changes · none                          │
│ Problems                             Alt+P   │
│ Edit as text…                                │
├──────────────────────────────────────────────┤
│ Revert to saved… · nothing to drop           │┌─────────────────────────────────────────┐
│ History                             Ctrl+R › ││ The newest snapshot  2026-11-28 10:20   │
├──────────────────────────────────────────────┤│ 2026-11-28 09:40                        │
│ Quit                                     q   │└─────────────────────────────────────────┘
└──────────────────────────────────────────────┘
                                  │ │red green yellow magenta cyan white                          │
                                  │ │grey red green yellow magenta cyan white                     │
                                  │ │Bold text and italic text beside plain text.                 │
                                  │ │┌──────────┬──────────┐                                      │
                                  │ ││ name     │ size     │                                      │
                                  │ │├──────────┼──────────┤                                      │
                                  │ ││ plan.txt │ 1.8 KiB  │                                      │
                                  │ │└──────────┴──────────┘                                      │
                                  │ └─────────────────────────────────────────────────────────────┘
                                  │ Pictures need a terminal with kitty graphics.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Close  [Enter] Pick                                                                 [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. In the menu, the letters N, O, U, S, P, E, H and Q. The greyed items' letters are not marked. Highlighted: the Looks tab, and `History  Ctrl+R ›` in the menu.*

The command line still offers a merge. `vtium config update` merges the installed file's change into the draft, and stops with a list of the lines that both sides changed. `vtium config install --overwrite` installs over the change.

Where it leaves you: the save of 2026-11-28 at 10:20 holds My-Look at 12 pt without root's `osd = full`, and the console draws 12 pt: `padnoir · 3 problems`. History lists two versions: root's file of 10:05, listed at 10:20, and the file of 2026-11-12 08:53, listed at 09:40.
