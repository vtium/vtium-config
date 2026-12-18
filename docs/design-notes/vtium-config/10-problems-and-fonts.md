# Problems and fonts not yet active

Where this chapter starts: padnoir is the file of 2026-11-28 11:30, with two terminals: `padnoir · 3 problems`. The person keeps padnoir and travel, and travel holds one change not saved, My-Look at 14 pt. History lists four versions.

The three problems have been in the top row since [chapter 1](01-first-run.md). They are warnings, so Save has worked with them all along, but each one is something padnoir draws without. All three concern the fonts of the font set cullet-mono, which My-Look uses. This chapter goes through them.

## The Problems screen

Alt+P, File › Problems, or a click on "3 problems" opens the Problems screen over the whole viewer. Each problem says in one sentence what is wrong, wrapped to the screen, and its first line ends with the key that fixes it, such as `[f] Activate the font`. Problems that stop Save come first, then the warnings, each group in the tabs' order. F1 opens the rest of the highlighted problem: where it is, as the tab or the file and its line number, and what to do. [ADR-1403](../../architecture/platform/ADR-1403-vtium-conf-holds-the-configuration-as-one-flow-from-the-displays-to-the-input-devices-and-vtium-config-draws-it.md) D11 sets the screen.

One of padnoir's three problems comes from `vtium check-config`, the console's own check: the font set names Symbols Nerd Font Mono, which is not installed. The TUI adds two problems of its own from the fonts it finds: a font that the configuration uses is not active, and NotoColorEmoji.ttf fails the trust rule. The check also says that ter-u16n.otb is not active. The screen leaves that line out, because the TUI's own line about Terminus covers it.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Problems
 4 warnings. Save still works, and [f] fixes the highlighted one.

 Nothing stops Save.

 Warnings: Save still works
   Fonts                                                                                    [f] Fix
     1 font that the configuration uses is not active
     To fix the problem, activate the font. [f] runs Activate needed fonts.
   Fonts                                                                                    [f] Fix
     NotoColorEmoji.ttf cannot be activated: it fails the trust rule.
     /usr/local/share/fonts/NotoColorEmoji.ttf: the file belongs to user 1000, and only root may own
     it. To resolve this, make root the owner of the file and of each folder above it, and let
     nobody else write them.
   cullet-mono.vtfrit line 1                                                                [f] Fix
     The font /usr/share/fonts/misc/ter-u16n.otb is not active. vtium treats the font as missing and
     draws its characters from the next font in the font set. A font is active while
     /etc/vtium/batch.conf lists the path of the font file. To activate the font, press [Space] on
     it in vtium-config's Fonts tab, or run vtium-config activate with the path of the file. Then
     install the change.
   vtium.conf                                                                               [f] Fix
     Font set cullet-mono needs the font Symbols Nerd Font Mono, and no font of that name is
     installed. To install a font that a font set needs, see
     https://vtium.github.io/vtium/fonts/#install-a-missing-font.
     To resolve the problem, make the font files available on this machine. Install the package
     ttf-nerd-fonts-symbols-mono.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [f] Fix  [F1] Help  [Esc] Close  [Ctrl+Z] Undo  [Ctrl+Y] Redo  [Ctrl+F] Find              [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the first problem's three lines, `Fonts` and `1 font the configuration uses is not active`. On padnoir itself the check names line 2 of cullet-mono.vtfrit, the line that names ter-u16n.otb; the machine that drew this screen always writes line 1.*

Nothing is cut at the screen's edge. Where the check's words say what is missing but not what to do, F1 adds it. For Symbols Nerd Font Mono, F1 reads "To resolve the problem, make the font files available on this machine." It names the package that installs the font, since vtium's catalog knows it: ttf-nerd-fonts-symbols-mono.

## The fixes

Every problem offers its fix, and the key at the end of its line says what the fix does. `f`, Enter, or a click on the line plays the fix of the highlighted problem. [ADR-1403](../../architecture/platform/ADR-1403-vtium-conf-holds-the-configuration-as-one-flow-from-the-displays-to-the-input-devices-and-vtium-config-draws-it.md) D11 keeps one table from each kind of problem to its fix. Each fix is a short macro in the format of [chapter 11](11-macros.md): a few keys that go to the place where the problem is solved. Where vtium-config can make the change itself, the macro makes it too. Each fix ends with `Expect At` at the place it promises, so a fix that leaves the TUI anywhere else stops with a failure. The fix for fonts that are installed but not active reads:

```text
# Fonts the configuration uses that are not active: the Fonts tab's
# Activate needed fonts activates them as one change.
Alt+N
Expect At fonts
A
Expect At fonts
```

*Marks: none. The macro file fonts-not-active.vtmacro, from vtium-config-core's table of fixes.*

[ADR-1208](../../architecture/font/ADR-1208-vtium-config-s-tui-plays-macros-short-scripts-of-keys-and-checks-in-a-subset-of-vhs-s-tape-format-on-a-scratch-copy-unless-a-live-run-is-asked-for-and-allowed.md) D11 says how a fix plays. vtium-config closes what is open over the tab, then plays the macro in the open session, on the open document. A fix plays no scratch copy and no live run, so the top row stays as it is. No fix presses Save, so Undo takes the change back and Save makes it real, as with any other change. A key from the terminal stops a fix the way it stops any macro.

Some problems have no fix that vtium-config can make. Their macro only goes to the place, and the message row then says what is left to do. `[f] Edit the font set` on the Symbols Nerd Font Mono line opens the Looks tab on the font set cullet-mono, with the search kept so the set stays in view.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Font sets                        │ Font set cullet-mono                   used by My-Look, Evening
   cullet-mono                    │
                                  │ The console reads it without errors.
                                  │
                                  │ Fonts by role
                                  │   Text          Cullet Mono                       ● active
                                  │   Text          …sr/share/fonts/misc/ter-u16n.otb ○ not active
                                  │   Text          …l/share/fonts/NotoColorEmoji.ttf ○ not active
                                  │   Text          Symbols Nerd Font Mono            ✗ missing
                                  │
                                  │ ┌ drawn in the console's current font ────────────────────────┐
                                  │ │                                                             │
                                  │ │                                                             │
                                  │ │                                                             │
                                  │ │                                                             │
                                  │ │                                                             │
                                  │ │                                                             │
                                  │ │                                                             │
                                  │ │                                                             │
                                  │ │                                                             │
                                  │ │                                                             │
                                  │ │                                                             │
                                  │ └─────────────────────────────────────────────────────────────┘
                                  │
 No automatic fix: make the font files available on this machine, or pick another font set.
 ? ^cullet-mono $cullet-mono                          ^start  $end  *anywhere · case ignored · name
────────────────────────────────────────────────────────────────────────────────────────────────────
 [?] Search  [Esc] Clear  [F1] Help  [Ctrl+F] Find
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, and row 4, `cullet-mono`.*

Root installs that font from a package, so the person leaves it, and Esc clears the search. `[f] Go to the font` on the NotoColorEmoji.ttf line goes to the Fonts tab and says "No automatic fix: the font's owner or mode must change ([F1] on the font says how)." Root has to own the file before vtium trusts it, so the person leaves that one too.

A problem also offers its fix where it shows on its own screen: on a look's card, on a font set's detail, and on a setting's row in Settings. Enter on My-Look in the Looks tab opens its card, with Name highlighted. The card keeps the font set's fonts with their marks under `▸ More details`, and its action bar offers `[f] Fix` beside `[A] Activate`.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 My-Look
   Used by        console  [u] Use on this console
   Name           My-Look
   Font           Cullet Mono
   Size           12 pt
   Color scheme   vga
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
 [Enter] Choose  [Esc] Back  [A] Activate  [f] Fix  [u] Use  [Ctrl+S] Save  [.] More       [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 5, `Name  My-Look`.*

Under More details, Enter on the Fonts by role line opens what the look still misses, with the reason for each font. Only Terminus is installed and trusted, and only waits to be activated.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 My-Look › What it still misses

   Text: ter-u16n.otb is installed and ○ not active. [A] activates it.
   Text: NotoColorEmoji.ttf is ○ not active: it fails trust, so vtium never activates it.
   /usr/local/share/fonts/NotoColorEmoji.ttf: the file belongs to user 1000, and only root may
   own it.
   Text: Symbols Nerd Font Mono is ✗ missing: it is not installed. To resolve this, make the font
   files available on this machine. Install the package ttf-nerd-fonts-symbols-mono.

   [A] activates the 1 font that can be activated.
















────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Choose  [Esc] Back  [A] Activate  [f] Fix  [u] Use  [.] More                      [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab.*

## Activate needed fonts

A font draws on the console only while the batch, the file that lists the active resources, holds it. So a look whose font set names a font that is installed but not active draws without that font, and Terminus has been missing from My-Look. vtium-config lists, for the open configuration, every font that its font sets would draw and that is installed and trusted but not active. A font that a `-PATH` line or a masked list turns off on purpose does not count. [ADR-1205](../../architecture/font/ADR-1205-a-look-is-assembled-from-the-active-resources-and-a-resource-can-be-activated-only-from-a-root-owned-folder-on-a-filesystem-that-stays-mounted.md) D4 says which fonts count.

The Fonts tab's second row offers to activate them, with the count, and so does `[A] Activate needed (1)` on the action bar. The tab lists the fonts as a tree: Bitmap or Outline, then the class, then the family and its styles. Terminus sits under Bitmap › OpenType bitmaps, as one style, Regular 8×16, in the file ter-u16n.otb. Once activated, it also joins Active fonts, the last group of the tree below a divider, marked `● not saved` until Save, beside the fonts that batch.conf and vtium-fonts.conf already activate.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Show: All fonts ▾                         6 fonts · 3 active │ Terminus Regular
 ○ not all active · Activate needed fonts (1)                 │
 ▾ Bitmap                         2 fonts · 1 active          │ file    ter-u16n.otb
   ▾ OpenType bitmaps             1 font · 0 active           │ folder  /usr/share/fonts/misc
     ▾ Terminus                   ○ not active · My-Look · Re…│ kind    bitmap, monospaced, box dr…
       Regular 8×16  ter-u16n.otb ○ not active · My-Look      │ covers  Latin, Cyrillic
   ▸ Built into vtium             1 font · 1 active           │ sizes   8×16
 ▾ Outline                        4 fonts · 2 active          │ state   ○ not active
   ▸ Monospace                    2 fonts · 2 active          │ trust   trusted
   ▸ Sans serif                   1 font · 0 active           │ used by My-Look, Evening
   ▸ Symbols and glyphs           1 font · 0 active           │
 ▾ Not installed                  named by a font set         │ [Space] or [A] activates it
   Symbols Nerd Font Mono         ✗ missing · My-Look         │
  ─────────────────────────────────────────────────────────── │ This terminal shows no pictures.
 ▸ Active fonts                   3 fonts                     │
                                                              │
┌ sample characters ────────────────────────────────────────┐ │
│                                                           │ │
│                                                           │ │
│                                                           │ │
│                                                           │ │
│                                                           │ │
│                                                           │ │
│                                                           │ │
│                                                           │ │
└───────────────────────────────────────────────────────────┘ │
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Space] Activate  [A] Activate needed (1)  [Ctrl+S] Save  [.] More            [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Fonts tab, and row 8, `Regular 8×16  ter-u16n.otb ○ not active · My-Look`.*

The person goes back to the Problems screen and presses `[f]` on its first problem. The fix plays: Alt+N opens the Fonts tab, and `A` puts every such font into the configuration's batch as one change, through the same path as Space on one font. Nothing is activated on the machine until Save. The message row says what the fix did, and F1 lists the two fonts it cannot activate with their reasons.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 2 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Show: All fonts ▾                         6 fonts · 4 active │ Terminus Regular
 ○ not all active · padnoir's fonts: 1 fails trust, 1 missing │
 ▾ Bitmap                         2 fonts · 2 active          │ file    ter-u16n.otb
   ▾ OpenType bitmaps             1 font · 1 active           │ folder  /usr/share/fonts/misc
     ▾ Terminus                   ● active · My-Look · Regula…│ kind    bitmap, monospaced, box dr…
       Regular 8×16  ter-u16n.otb ● active                    │ covers  Latin, Cyrillic
   ▸ Built into vtium             1 font · 1 active           │ sizes   8×16
 ▾ Outline                        4 fonts · 2 active          │ state   ● active
   ▸ Monospace                    2 fonts · 2 active          │ trust   trusted
   ▸ Sans serif                   1 font · 0 active           │         changed, not saved
   ▸ Symbols and glyphs           1 font · 0 active           │ used by My-Look, Evening
 ▾ Not installed                  named by a font set         │
   Symbols Nerd Font Mono         ✗ missing · My-Look         │ This terminal shows no pictures.
  ─────────────────────────────────────────────────────────── │
 ▸ Active fonts                   4 fonts                     │
┌ sample characters ────────────────────────────────────────┐ │
│                                                           │ │
│                                                           │ │
│                                                           │ │
│                                                           │ │
│                                                           │ │
│                                                           │ │
│                                                           │ │
│                                                           │ │
└───────────────────────────────────────────────────────────┘ │
 Activated 1 font the configuration uses. 2 more cannot be activated ([F1]).
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Space] Deactivate  [Ctrl+F] Search  [Enter] Open  [Ctrl+S] Save  [.] More    [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Fonts tab, and row 8, `Regular 8×16  ter-u16n.otb ● active`.*

The top row now counts two problems. The document itself activates Terminus, so its problem leaves the screen. On My-Look's card, `[f] Fix` does the same through the card's own `[A]`, and on the font set's detail through Activate needed fonts.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 2 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Problems
 2 warnings. Save still works, and [f] fixes the highlighted one.

 Nothing stops Save.

 Warnings: Save still works
   Fonts                                                                                    [f] Fix
     NotoColorEmoji.ttf cannot be activated: it fails the trust rule.
     /usr/local/share/fonts/NotoColorEmoji.ttf: the file belongs to user 1000, and only root may own
     it. To resolve this, make root the owner of the file and of each folder above it, and let
     nobody else write them.
   vtium.conf                                                                               [f] Fix
     Font set cullet-mono needs the font Symbols Nerd Font Mono, and no font of that name is
     installed. To install a font that a font set needs, see
     https://vtium.github.io/vtium/fonts/#install-a-missing-font.
     To resolve the problem, make the font files available on this machine. Install the package
     ttf-nerd-fonts-symbols-mono.

 Problems that stop Save come first, then warnings. Each group follows the order of the tabs.







────────────────────────────────────────────────────────────────────────────────────────────────────
 [f] Fix  [F1] Help  [Esc] Close  [Ctrl+Z] Undo  [Ctrl+Y] Redo  [Ctrl+F] Find              [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the first problem's four lines, `Fonts` and `NotoColorEmoji.ttf cannot be activated: it fails the trust rule.`*

A fix is a change like any other, so Ctrl+Z takes it back. The message row names what Undo took back, and Ctrl+Y puts it back again.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 4 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Show: All fonts ▾                         6 fonts · 3 active │ Terminus Regular
 ○ not all active · Activate needed fonts (1)                 │
 ▾ Bitmap                         2 fonts · 1 active          │ file    ter-u16n.otb
   ▾ OpenType bitmaps             1 font · 0 active           │ folder  /usr/share/fonts/misc
     ▾ Terminus                   ○ not active · My-Look · Re…│ kind    bitmap, monospaced, box dr…
       Regular 8×16  ter-u16n.otb ○ not active · My-Look      │ covers  Latin, Cyrillic
   ▸ Built into vtium             1 font · 1 active           │ sizes   8×16
 ▾ Outline                        4 fonts · 2 active          │ state   ○ not active
   ▸ Monospace                    2 fonts · 2 active          │ trust   trusted
   ▸ Sans serif                   1 font · 0 active           │ used by My-Look, Evening
   ▸ Symbols and glyphs           1 font · 0 active           │
 ▾ Not installed                  named by a font set         │ [Space] or [A] activates it
   Symbols Nerd Font Mono         ✗ missing · My-Look         │
  ─────────────────────────────────────────────────────────── │ This terminal shows no pictures.
 ▸ Active fonts                   3 fonts                     │
┌ sample characters ────────────────────────────────────────┐ │
│                                                           │ │
│                                                           │ │
│                                                           │ │
│                                                           │ │
│                                                           │ │
│                                                           │ │
│                                                           │ │
│                                                           │ │
└───────────────────────────────────────────────────────────┘ │
 Undid Activate needed fonts (1). [Ctrl+Y] redoes it.
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Space] Activate  [A] Activate needed (1)  [Ctrl+S] Save  [.] More            [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Fonts tab, and row 8, `Regular 8×16  ter-u16n.otb ○ not active · My-Look`.*

The person presses Ctrl+Y, and Terminus is active in the document again.

### When the check refuses the file

Warnings never stop a save, but an error makes `vtium check-config` refuse the file. Had the person also typed `palette = solarised` in Settings, the check would refuse it. Save's review would then list the error first, with its place and its line, under "1 problem to fix". Under the error, the review says what the person can do. They can fix it: Esc goes back, and Alt+P there lists the problems. They can stop and come back later, because the draft already keeps every change. Or they can save anyway, and the review says what that means for the console. Ctrl+S on the review then asks "Save anyway, with 1 problem? vtium may fall back to its defaults." on the message row, and a yes saves the file as it is. `[f] Fix` on a setting's problem goes to the key in Settings and says what to do there.

```text


┌ Save to /etc/vtium/vtium.conf ──────────────────────────────────────────────────────────────── × ┐
│  1 change · fonts unchanged                                                                      │
│                                                                                                  │
│  @@ [look big]                                                                                   │
│      3  [look big]                                                                               │
│      4  font-name = proof                                                                        │
│      5 +font-size = 11                                                                           │
│                                                                                                  │
│  1 problem to fix: vtium check-config refuses the file as it is.                                 │
│    Flow  line 9: palette = solarised needs a built-in palette                                    │
│  To fix it: [Esc] goes back, and [Alt+P] there lists the problems.                               │
│  To come back later, stop here. The draft keeps your changes.                                    │
│  To save anyway, press [Ctrl+S] again. vtium-config asks first.                                  │
│    If vtium cannot use the file, vtium may fall back to its defaults.                            │
│    vtium keeps its current configuration if vtium cannot use the file.                           │
│    You can decline each restart that vtium-config offers.                                        │
│    History keeps the replaced file. Use this snapshot puts the file back.                        │
│  1 warning: you can save with it, or fix it first.                                               │
│    Flow  1 keyboard and 2 pointers are in no route                                               │
│                                                                                                  │
│  vtium on each VT reloads the new vtium.conf.                                                    │
│  Before the install, vtium-config offers a restart where a change needs one.                     │
│  sudo asks for your password once.                                                               │
│                                                                                                  │
│                                                                                                  │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘


```

*Marks: Bold: the title `Save to /etc/vtium/vtium.conf` and `1 change · fonts unchanged`. This screen is drawn from the screen baselines (the snapshot save-stopped of vtium-config-tui), on the screen baselines' machine, whose one change sets the look big to 11 pt. The snapshot draws Save's sheet alone, without the frame around it.*

## Saving the font

The person presses Ctrl+S. Under "What saving changes:", Save's review counts one font activation, and it says that activations and deactivations apply at once. The two problems that stay follow: the missing Symbols Nerd Font Mono with its choice, and the warning about NotoColorEmoji.ttf.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help  padnoir ● 1 not saved · 2 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
┌ Save to /etc/vtium/vtium.conf ──────────────────────────────────────────────────────────────── × ┐
│  What saving changes:                                                                            │
│    1 font activation                                                                             │
│                                                                                                  │
│  A font required by a font set is missing:                                                       │
│    Symbols Nerd Font Mono, in the font set cullet-mono                                           │
│  [Enter] Save anyway · [f] Go to the font set · [Esc] Cancel                                     │
│  If you save anyway, vtium draws the text from the set's other fonts.                            │
│                                                                                                  │
│  1 warning: you can save with it, or fix it first.                                               │
│    Fonts       You cannot activate NotoColorEmoji.ttf. The font fails the trust rule.            │
│  [Esc] goes back, and [Alt+P] there lists the problems to fix.                                   │
│                                                                                                  │
│  Activations and deactivations apply at once.                                                    │
│  Save runs sudo vtium-config apply, and sudo asks for your password once.                        │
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
 [Ctrl+S] Save  [w] Whole file  [Esc] Cancel  [f] Go to the font set  [F1] Help  [.] More  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Fonts tab.*

Ctrl+S on the review saves, and sudo asks for the password once. The save only activates a font, and a reload applies the list of active fonts at once, so Save asks nothing about a restart. The save has nothing more to say, so Save closes its review and goes back to the Fonts tab, where the message row starts "Saved /etc/vtium/vtium.conf: 1 change." Terminus draws in My-Look from then on, in the sessions that already run.

After the save, vtium-config reads the batch again, because the save activated a font. So the Fonts tab shows Terminus as active, and the top row counts `padnoir · 2 problems`.

Where it leaves you: the save of 2026-11-28 at 12:10 activates Terminus. Noto Color Emoji and Symbols Nerd Font Mono stay missing, so vtium-config counts `padnoir · 2 problems`. History lists five versions, the newest the file that the save of 12:10 replaced.
