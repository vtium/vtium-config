# Problems and fonts not yet active

Where this chapter starts: padnoir is the file of 2026-11-28 11:30, with two terminals: `padnoir · 3 problems`. The person keeps padnoir and travel, and travel holds one change not saved, My-Look at 14 pt. History lists four versions.

The three problems have been in the top row since [chapter 1](01-first-run.md). They are warnings, so Save has worked with them all along, but each one is something padnoir draws without. All three concern the fonts of the font set cullet-mono, which My-Look uses. This chapter goes through them.

## The Problems screen

Alt+P, File › Problems, or a click on "3 problems" opens the Problems screen over the whole viewer. Each problem says in one sentence what is wrong, wrapped to the screen, and its first line ends with the key that fixes it, such as `[f] Activate the font`. Problems that stop Save come first, then the warnings, each group in the tabs' order. F1 opens the rest of the highlighted problem: where it is, as the tab or the file and its line number, and what to do. [ADR-1403](../../architecture/platform/ADR-1403-vtium-conf-holds-the-configuration-as-one-flow-from-the-displays-to-the-input-devices-and-vtium-config-draws-it.md) D11 sets the screen.

[Chapter 1](01-first-run.md#the-problems) shows the same three warnings. The console's check and the TUI both find that Terminus is inactive, so the list shows the warning once. For Symbols Nerd Font Mono, F1 names the package that supplies the missing font, `ttf-nerd-fonts-symbols-mono`.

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

A fix can also take the person to a choice. On the Symbols Nerd Font Mono warning, `[f] Edit the font set` opens the form for cullet-mono. The person can choose another font or leave the set as it is until the administrator installs the missing font. Esc leaves the form unchanged.

Back in Problems, `[f] Go to the font` highlights Noto Color Emoji in the Fonts tab. The file belongs to user 1000. vtium requires root to own it, so the person leaves that file alone too.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 Show: File types ▾                        5 files · 2 active │ Noto Color Emoji Regular
 ○ not all active · Activate needed fonts (1)                 │
 ▾ Bitmap                         1 file · 0 active           │ file     NotoColorEmoji.ttf
   ▸ OpenType bitmaps             1 file · 0 active           │ folder   /usr/local/share/fonts
   ▸ Built into vtium                                         │ kind     outline, proportional,
 ▾ Outline                        4 files · 2 active          │          color emoji
   ▸ Monospace                    2 files · 2 active          │ Proportional: text in this font
   ▸ Sans serif                   1 file · 0 active           │ looks uneven because the console
   ▾ Symbols and glyphs           1 file · 0 active           │ draws each character in its own
     ▾ Noto Color Emoji           ○ not active · fails trust …│ grid cell.
       Regular  NotoColorEmoji.t… ○ not active · fails trust  │ covers   no script in full
 ▾ Not installed                  named by a font set         │ sizes    any
   Symbols Nerd Font Mono         ✗ missing · My-Look         │ state    ○ not active · fails trust
  ─────────────────────────────────────────────────────────── │ trust    fails:
 ▸ Active fonts                   2 files                     │          /usr/local/share/fonts/Not
┌ sample characters ────────────────────────────────────────┐ │          oColorEmoji.ttf: the file
│                                                           │ │          belongs to user 1000, and
│                                                           │ │          only root may own it.
│                                                           │ │ repeats  a package installed the
│                                                           │ │          same file as
│                                                           │ │          /usr/share/fonts/noto/Noto
│                                                           │ │          ColorEmoji.ttf
│                                                           │ │ used by  My-Look
│                                                           │ │
└───────────────────────────────────────────────────────────┘ │ This terminal shows no pictures.
 No automatic fix. Change the font file's owner or permissions. [F1] Help
────────────────────────────────────────────────────────────────────────────────────────────────────
 [Space] Activate  [A] Activate needed (1)  [Ctrl+S] Save  [.] More            [F10] Menu  [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Fonts tab and row 13, `Regular  NotoColorEmoji.t…`.*

A problem also offers its fix where it shows on its own screen: on a look's card, on a font set's detail, and on a setting's row in Settings. Enter on My-Look in the Looks tab opens its card, with Name highlighted. The card keeps the font set's fonts with their marks under `▸ More details`, and its action bar offers `[f] Fix` beside `[A] Activate`.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 My-Look · [u] Try it now
   Used by        console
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
 [Enter] Choose  [Esc] Back  [A] Activate  [f] Fix  [n] Next  [Ctrl+S] Save  [.] More      [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab, row 5, `Name  My-Look`.*

The person opens More details and presses Enter on Fonts by role. Under “What the look still misses”, each font has a reason. Only Terminus is ready to activate.

```text
 File ▾  Actions ▾ │ Fonts  Effects  Looks  Flow  Settings  Help                padnoir · 3 problems
────────────────────────────────────────────────────────────────────────────────────────────────────
 My-Look › What the look still misses

   Text: ter-u16n.otb is installed but ○ not active. [A] activates the font.
   Text: NotoColorEmoji.ttf is ○ not active and fails the trust rule. vtium never activates a
   font that fails the trust rule. /usr/local/share/fonts/NotoColorEmoji.ttf: the file belongs to
   user 1000, and only root may own it.
   Text: Symbols Nerd Font Mono is ✗ missing: the font is not installed. To resolve the problem,
   make the font files available on this machine. Install the package
   ttf-nerd-fonts-symbols-mono.

   [A] activates the 1 font that vtium-config can activate.















────────────────────────────────────────────────────────────────────────────────────────────────────
 [Enter] Choose  [Esc] Back  [A] Activate  [f] Fix  [n] Next  [Ctrl+S] Save  [.] More      [q] Quit
```

*Marks: Bold and underlined, the top row's Alt letters F, A, n, E, L, o, S, H. Highlighted: the Looks tab.*

## Activate needed fonts

A font draws on the console only while the batch, the file that lists the active resources, holds it. So a look whose font set names a font that is installed but not active draws without that font, and Terminus has been missing from My-Look. vtium-config lists, for the open configuration, every font that its font sets would draw and that is installed and trusted but not active. A font that a `-PATH` line or a masked list turns off on purpose does not count. [ADR-1205](../../architecture/font/ADR-1205-a-look-is-assembled-from-the-active-resources-and-a-resource-can-be-activated-only-from-a-root-owned-folder-on-a-filesystem-that-stays-mounted.md) D4 says which fonts count.

Fonts for text lists families. File types shows the files behind them. Here the Fonts tab already shows File types, so the person follows Bitmap › OpenType bitmaps › Terminus. The file `ter-u16n.otb` supplies the Regular style at 8×16.

The person returns to Problems and presses `[f] Activate the font` on the first warning. The fix presses Alt+N to open Fonts, then `[A] Activate needed (1)` to add Terminus to the draft. The same key on My-Look's card activates the fonts that look needs. Save applies the change to the machine.

The top row now reads `padnoir ● 1 not saved · 2 problems`. F1 explains why vtium-config cannot activate Noto Color Emoji or Symbols Nerd Font Mono. Ctrl+Z undoes the activation and brings the count back to three. Ctrl+Y restores the change.

### When the check refuses the file

Warnings never stop a save, but an error makes `vtium check-config` refuse the file. Had the person also typed `palette = solarised` in Settings, the check would refuse it. Save's review would then list the error first, with its place and its line, under "1 problem to fix". Under the error, the review says what the person can do. They can fix it: Esc goes back, and Alt+P there lists the problems. They can stop and come back later, because the draft already keeps every change. Or they can save anyway, and the review says what that means for the console. Ctrl+S on the review then asks "Save anyway, with 1 problem? vtium may fall back to its defaults." on the message row, and a yes saves the file as it is. `[f] Fix` on a setting's problem goes to the key in Settings and says what to do there.

```text


┌ Save to /etc/vtium/vtium.conf ──────────────────────────────────────────────────────────────── × ┐
│  What saving changes:                                                                            │
│    The look big uses JetBrains Mono at 11 pt.                                                    │
│                                                                                                  │
│  1 problem to fix: vtium check-config refuses the file as it is.                                 │
│    Flow  line 9: palette = solarised needs a built-in palette                                    │
│  To fix it: [Esc] goes back, and [Alt+P] there lists the problems.                               │
│  You can stop here and resume later. Your changes are still in the draft.                        │
│  To save anyway, press [Ctrl+S] again. vtium-config asks first.                                  │
│    If vtium cannot use the file, vtium may fall back to its defaults.                            │
│    vtium keeps its current configuration if vtium cannot use the file.                           │
│    You can decline each restart that vtium-config offers.                                        │
│    History keeps the replaced file. Use this snapshot puts the file back.                        │
│  1 warning: you can save with it, or fix it first.                                               │
│    Flow  1 keyboard and 2 pointers are in no path                                                │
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
└──────────────────────────────────────────────────────────────────────────────────────────────────┘


```

*Marks: Bold, the title `Save to /etc/vtium/vtium.conf` and `What saving changes:`. The TUI's `save-stopped` screen baseline shows the review alone. On that machine, the change sets the look big to 11 pt.*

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

The person presses Ctrl+S in the review and enters the password for sudo. A reload applies the new list of active fonts to sessions already running. Save closes the review and returns to Fonts, where Terminus now appears as active.

Where it leaves you: the save of 2026-11-28 at 12:10 activates Terminus. Noto Color Emoji and Symbols Nerd Font Mono stay missing, so vtium-config counts `padnoir · 2 problems`. History lists five versions, the newest the file that the save of 12:10 replaced.
