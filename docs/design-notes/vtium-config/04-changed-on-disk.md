# When the file changed on disk

Where this chapter starts: the save of 2026-11-28 at 09:40 wrote `font-size = 11` into `/etc/vtium/vtium.conf`, and the console draws 11 pt: `padnoir · 4 problems`. History holds one version, the file of 2026-11-12 08:53, which reads 09:40, when the save replaced it.

## Two changes at once

vtium-config is still open. At 10:05, in a shell on another VT, the person runs `sudoedit /etc/vtium/vtium.conf` and adds the line `osd = full` under `version = 1`. With it, vtium shows a line across the top of the screen after each console switch, naming the console. That edit happens outside vtium-config, and padnoir knows nothing of it yet.

Back in vtium-config, 11 pt still looks small. On the Looks tab, the person opens My-Look's card with Enter and picks 12 pt in the Size line's list box. The top row counts one change not saved, and Ctrl+S opens Save.

## The review shows the other change

Save reads the installed file again before it shows anything, and that file is no longer the one padnoir was made from. Every editor meets this case, a file changed on disk while someone edited it. So the review shows that file's change beside the person's own: root's added line 2, then the person's change of `font-size`. A line says whether the two touch the same lines, and here they do not. The top row still counts one change, the one step the person took since the save. [ADR-1403](../../architecture/platform/ADR-1403-vtium-conf-holds-the-configuration-as-one-flow-from-the-displays-to-the-input-devices-and-vtium-config-draws-it.md) D8 sets the choices.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
┌ Save to /etc/vtium/vtium.conf ──────────────────────────────────────────────────────────────── × ┐
│  The file changed on disk since you opened it. Its change:                                       │
│  @@ settings                                                                                     │
│      1  version = 1                                                                              │
│      2 +osd = full                                                                               │
│  Your changes do not touch those lines.                                                          │
│                                                                                                  │
│  Your change:                                                                                    │
│  @@ [look My-Look]                                                                               │
│      2  [look My-Look]                                                                           │
│      3  font-name = cullet-mono                                                                  │
│      4 -font-size = 11                                                                           │
│      4 +font-size = 12                                                                           │
│      5  palette = vga                                                                            │
│                                                                                                  │
│    [u] Update      bring the file's change into yours, then review again                         │
│    [o] Overwrite   save yours; History keeps the file that they replace                          │
│    [r] Revert      read the file from disk again and drop your changes                           │
│                                                                                                  │
│                                                                                                  │
│                                                                                                  │
│                                                                                                  │
│                                                                                                  │
│                                                                                                  │
│                                                                                                  │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
────────────────────────────────────────────────────────────────────────────────────────────────────
 [u] Update  [o] Overwrite  [r] Revert  [Esc] Cancel  [F1] Help  [Ctrl+F] Find             [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab. In color, the `-` rows are red and the `+` rows green.*

Four choices follow, each a button of the action bar:

- `[u]` Update brings the file's change into the document. It merges three ways, from the file padnoir was made from, padnoir itself and the installed file, and then shows the review again.
- `[o]` Overwrite keeps the document as it is, over the file's change. It shows Save's review against the file on disk, where saving takes root's line out, and Ctrl+S there saves. The file it replaces stays in History, so File › History can bring it back.
- `[r]` Revert asks first on the message row, counting what is lost, then starts the document again from the installed file and drops the person's changes.
- Esc cancels and changes nothing.

The person presses `[u]`. The merge is one step of the undo history. The review shows again, against the installed file as root left it. Only the size differs from it now, so the review shows one changed line. The review and the top row count the steps since the save, so both count two changes: the size and the merge. The line numbers have moved down by one, because root's line sits above My-Look.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 2 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
┌ Save to /etc/vtium/vtium.conf ──────────────────────────────────────────────────────────────── × ┐
│  2 changes · fonts unchanged                                                                     │
│                                                                                                  │
│  A font set names a font that this machine lacks:                                                │
│    Symbols Nerd Font Mono, in the font set cullet-mono                                           │
│  [Enter] Save anyway · [f] Go to the font set · [Esc] Cancel                                     │
│  If you save anyway, vtium draws the text from the set's other fonts.                            │
│                                                                                                  │
│  @@ [look My-Look]                                                                               │
│      3  [look My-Look]                                                                           │
│      4  font-name = cullet-mono                                                                  │
│      5 -font-size = 11                                                                           │
│      5 +font-size = 12                                                                           │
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

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab. In color, line 5's `-` row is red and its `+` row green.*

The review lists all four problems, as the top row counts them, because it shows what the check found in the merged file.

Ctrl+S saves through sudo, as in [chapter 3](03-saving.md). vtium-config records the installed file as the person saw it, so the root side still refuses a file that changes again after this review. Both changes take effect in place, so Save asks nothing about a restart. The vtium on VT 1 reloads the new file and draws 12 pt. Nothing watches the file, so vtium had not read root's `osd = full` before, and this reload applies it as well.

The undo history survives the save, so File's first step still names the merge: `Undo Update from the installed file`. History keeps each file that a save replaced, listed by when the save replaced it. This save replaced root's file, so History lists that file at 10:20, above the file of 2026-11-12 at 09:40. The file saved at 09:40 is not in it, because root's edit replaced that one outside vtium-config.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
┌───────────────────────────────────────────────┐───────────────────────────────────────────────────
│ New…                                          │          The display group console uses this look
│ Open                                        › │
├───────────────────────────────────────────────┤  cullet-mono
│ Undo Update from the installed file  Ctrl+Z   │  12 pt
│ Redo · nothing to redo               Ctrl+Y   │  vga
├───────────────────────────────────────────────┤  No filter
│ Save… · nothing to save              Ctrl+S   │  vtium's own pictures, from vtium.conf
│ Show changes · none                           │  any
│ Problems                              Alt+P   │  ○ 1 font missing, 2 not active
│ Edit as text…                                 │  [Enter] says which and why
├───────────────────────────────────────────────┤e console's current font ────────────────────────┐
│ Revert to saved… · nothing to drop            │┌──────────────────────┐                         │
│ History                                     › ││ 2026-11-28 10:20     │09:12 drafts             │
├───────────────────────────────────────────────┤│ 2026-11-28 09:40     │09:14 plan.txt           │
│ Quit                                      q   │└──────────────────────┘17:40 build.sh           │
└───────────────────────────────────────────────┘notes$ colors                                    │
   solarized                      │ │red green yellow magenta cyan white                          │
   solarized-black                │ │grey red green yellow magenta cyan white                     │
   solarized-white                │ │Bold text and italic text beside plain text.                 │
   soft-black                     │ │┌──────────┬──────────┐                                      │
   base16-dark                    │ ││ name     │ size     │                                      │
   base16-light                   │ │├──────────┼──────────┤                                      │
   paper                          │ ││ plan.txt │ 1.8 KiB  │                                      │
   dusk                           │ │└──────────┴──────────┘                                      │
   loose                          │ └─────────────────────────────────────────────────────────────┘
   broken                         │ Pictures need a terminal with kitty graphics.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Esc] Close  [Enter] Pick                                                                 [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H, and in the menu the letters N, O, U, P, E, H and Q. The greyed items' letters are not marked. Highlighted: the Looks tab, and `History  ›` in the menu.*

## When both sides changed the same line

Had root also changed My-Look's size, say back to 10 pt, the review would say `Your changes and the file's change touch the same lines in 1 place.` Update then lists that place to settle, as a merge tool lists a conflict. The installed line sits above the person's, each with its own line number. `[m]` keeps the person's line and `[i]` takes the installed one, one place at a time, and the first line counts how many are settled. Esc cancels the update.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 2 not saved · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
┌ Save to /etc/vtium/vtium.conf ──────────────────────────────────────────────────────────────── × ┐
│  Both sides changed the same lines in 1 place: 0 of 1 settled.                                   │
│                                                                                                  │
│  installed     5  font-size = 10                                                                 │
│  mine          4  font-size = 12                                                                 │
│                                                                                                  │
│  [m] keeps mine and [i] takes the installed lines, one place at a time.                          │
│  Save appears once every place is settled. [Esc] cancels the update.                             │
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
 [m] Mine  [i] Installed  [Esc] Cancel  [F1] Help  [Ctrl+F] Find                      [Ctrl+C] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab.*

Once the last place is settled, here with `[m]`, Save's review shows again. Against the file on disk, it changes `font-size = 10` to `font-size = 12`, and root's `osd = full` stays in the file.

On the command line, `vtium config update` merges the installed file's change into the draft, and stops with a list of the lines that both sides changed. `vtium config install --overwrite` installs over the change.

Where it leaves you: the save of 2026-11-28 at 10:20 holds `osd = full` and My-Look at 12 pt, and the console draws 12 pt: `padnoir · 4 problems`. History lists two versions: root's file of 10:05, listed at 10:20, and the file of 2026-11-12 08:53, listed at 09:40.
