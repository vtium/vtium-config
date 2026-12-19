# Looks

A look is a [look NAME] section of vtium.conf: the font set, size, color scheme, pointer theme and vtlook that a display group draws with. This page holds the tasks in which a person makes, saves and uses a look. The [rules on every screen](every-screen.md) hold in each task.

The first three tasks below are drafts from the maintainer's guidelines of 2026-12-16. The others are the steering session's calls on the questions of [Gaps in today's flow](gaps.md#looks), marked "steering's call (override)" there. Each task waits for the maintainer's approval (ADR-1519 D2).

Each task names its hero shot: the screen where the task ends, and the terminal's size, which the maintainer judges by eye (ADR-1521 D10). A hero shot at 80×25 is vtium-config's TUI at its smallest size, where a cut text shows first.

## Saving a look and using a look

Save and Use are two actions with labels of their own. Save, on Ctrl+S, stores the look in vtium.conf with the rest of the configuration. A saved look changes no display until a display group names it.

Use is `u` on the Looks tab, on the highlighted look in the list or on the open look's card. Use applies the look to the person's own session at once, and vtium's banner counts down while the person decides (every screen rule 4). `k` in the banner confirms the look, so the console keeps drawing it until the person logs out. The configuration then gives the look to the console's display group, as one change that is not saved. Giving a look to a display group on the Flow tab, by setting the group's Look, changes the configuration and applies nothing. It is not Use.

On the command line, `vtium-config look use NAME` is the same Use, with the same banner (every screen rule 9).

## How do I create a new look?

The person starts on the Looks tab and chooses New. vtium-config makes a look under a default name, the first free one of new-look, new-look-2 and on, and opens its card on the name. The person types the look's name, Monoid-Nerd, which replaces new-look, and presses Enter. Enter with nothing typed keeps new-look. When another look has the typed name, vtium-config says so and offers to rename the look.

The person then sets the look's font and size on the card. The look is in the draft from the moment New makes it, and the top row counts it as not saved. The look is not saved yet, and saving it is the next task.

**Hero shot:** the new look's card at 80×25, with its font and size set and the top row counting the change.

The card for this task rewrites `looks/create-a-new-look.case`. `looks/make-a-look-on-the-command-line.case` does the same task with `vtium-config look add`, and each case names the other in its `see` line.

## How do I save a look without using it?

The person is on the look's card, or anywhere else in vtium-config, and presses Ctrl+S. Save stores the look in vtium.conf. No display group names the look, so the console draws as it did before. When two looks share a name, Save says so and offers to rename one before it saves.

**Hero shot:** the look's card at 80×25 after Save, with the message row saying that the configuration is saved.

No case covers this task yet. Its card adds one.

## I want to use a look that no terminal uses yet.

The person highlights the look on the Looks tab, or opens its card, and presses u. The console draws the look at once, and vtium's banner counts down across the top of the display.

The person presses k in the banner. The console keeps the look, and vtium-config counts one change that is not saved: "The look of display group console changed to big." vtium-config asks nothing of its own. Any other key in the banner, or the end of the countdown, puts the console back as it was. vtium-config then takes its change back, so the configuration does not change.

The person then presses Ctrl+S. Save's review lists the look's change with any other change that is not saved, and Ctrl+S confirms it. The console already draws the look, so Save installs with no second banner (every screen rule 5).

**Hero shot:** the console at 80×25 drawing big after `k`, with vtium-config's message row naming the change.

The card for this task rewrites `looks/use-a-look-that-no-terminal-uses.case`. The steps of `looks/use-a-whole-look-on-the-console.case` and `looks/try-a-size-of-a-look-on-the-console.case` end with a key that puts the console back, which the person now presses in vtium's banner, so their checks change too. `looks/make-a-look-and-use-it-on-the-console.case` makes the look first and then follows these steps.

## How do I use a look from the command line?

The person is at the shell on a vtium console and runs `vtium-config look use big`. The console draws big, and vtium's banner counts down. The person presses k. The command prints that the console keeps big, and that the configuration gives big to the console's display group as a change that is not saved. `vtium-config install` saves it later.

When the person presses another key, or lets the countdown end, the command prints that the console went back, and the draft does not change.

**Hero shot:** the shell at 80×25 after the command, with its line about the kept look.

No case covers this task yet. Its card adds `looks/use-a-look-from-the-command-line.case`.

## How do I use a bigger font on the console?

The person makes a look named big with a larger size, on the Looks tab. They press u on big and k in vtium's banner, so the console draws big. They press Ctrl+S to save.

The task gives the look to the console with Use, as a step. vtium.conf does not name big before the task starts.

**Hero shot:** the console at 80×25 drawing big, after Save's message row says that the configuration is saved.

The card for this task rewrites `looks/use-a-bigger-font-on-the-console.case`. Its Given drops the line `look = big`.

## I want to try a size of a look on the console.

The person opens the look's card and chooses Size. The size list shows each size with the grid it gives on the console, such as "24 pt  80×25". The person picks 24 pt in one step, and presses u. vtium's banner counts down, and the person presses another key, so the console goes back.

**Hero shot:** the size list at 80×25, each size with its grid beside it.

The card for this task rewrites `looks/try-a-size-of-a-look-on-the-console.case`. Its five steps that move the highlight to read each size's grid become "Set Size to 24 pt.".

## How do I change the font of a look?

The person opens plain's card on the Looks tab. Font set lists sets by name. To find one by family, the person opens Text font and picks the active family mono. vtium-config assigns a matching set or makes one. The top row counts one change (every screen rule 11).

The card shows the resulting Font set and Text font together. More details shows the pointer theme, the smallest cell, and the fonts by role.

**Hero shot:** plain's card at 80×25, with mono as its font and the top row counting the change.

The card for this task rewrites `looks/change-the-font-set-of-a-look.case` as `looks/change-the-font-of-a-look.case`. Its step 4, the Escape that kept the change, leaves.

## How do I see which terminals use a look?

The person highlights a look on the Looks tab. The preview beside the list names the display groups that use the look, on a line of its own. Highlighting changes nothing.

**Hero shot:** the Looks tab at 80×25, with big highlighted and the preview naming the display groups that use it.

`looks/check-which-terminal-uses-a-look.case` keeps its steps. The card that sets each label apart from its value (every screen rule 14) changes its checks.

## How do I check a look's font?

The person highlights a look on the Looks tab. The preview names both the font set and its text font. Pressing `s` shows a test card of symbols and writing systems. Pressing `s` again restores the usual sample. The preview leaves the console and the draft unchanged.

**Hero shot:** the Looks tab at 80×25, with each look's font and size under its name.

The card for this task rewrites `looks/check-a-look-s-font-set.case` as `looks/check-a-look-s-font.case`, whose steps 3 and 4 leave.

## How do I give each look its own pointer theme?

The person opens big's card, chooses More details, and sets its pointer theme. They move to small's card from big's card, with the keys the card offers for the next look, and set small's pointer theme there. They press Ctrl+S to save.

**Hero shot:** small's card at 80×25, with its pointer theme set and the bar showing the keys for the next and previous look.

The card for this task rewrites `looks/choose-the-pointer-theme-of-each-look.case`. The Escape that left big's card leaves, and a step that chooses More details comes before the pointer theme. The card that builds the keys chooses them and adds them to ADR-1403's key table.

## How do I let programs resize the console's grid?

The person goes to the Settings tab and turns allow-window-ops on. They press Ctrl+S. Save's review says that the setting takes effect when vtium starts again, and offers the restart. The person accepts it. Once vtium runs again, a program asks for a grid of 100 by 40 cells, and the console draws that grid.

**Hero shot:** the console at 80×25 before the program asks, and at its new grid after.

The card for this task rewrites `looks/let-programs-resize-the-console-s-grid.case`. Its steps 11 to 13, which set plain's size only to read its grid and leave the quit question open, leave. A step that runs a program asking for the grid takes their place, with a check of the console's grid.

## How do I make a font set from a font for each role?

The person highlights a font set under Font sets, which starts open below the looks. The bar reads `[n] New font set` there and `[n] New look` on a look. The person chooses New font set. The form offers a name and a row for each font role. Enter on the last row adds the set to the draft. Ctrl+S opens Save's review.

**Hero shot:** the font set's form at 80×25, with its default name and a font in each role.

The card for this task rewrites `looks/make-a-font-set-from-a-font-for-each-role.case`. The note that explains n on a font set leaves, and step 3 becomes "Choose New font set.".

## How do I remove a look?

The person highlights the look on the Looks tab and presses r. vtium-config asks once, and names the display groups that use the look. The person presses y. The look leaves the configuration as one change that is not saved. A built-in look stays, and vtium-config says so.

On the command line, `vtium-config look rm NAME` removes it.

**Hero shot:** the Looks tab at 80×25 after the removal, with the top row counting the change.

No case covers this task yet. Its card adds `looks/remove-a-look.case`.

## How do I copy a look?

The person highlights the look and presses c. vtium-config offers a name that no look has, and the person types another name or keeps it. Enter makes the copy, with every key the look sets, as one change that is not saved.

On the command line, `vtium-config look copy NAME NEW` makes the copy (every screen rule 9).

**Hero shot:** the copy's card at 80×25, with the top row counting the change.

No case covers this task yet. Its card adds `looks/copy-a-look.case`.

## How do I rename a look?

The person highlights the look and presses F2. They type the new name and press Enter. Each display group that named the old name names the new one, as one change. vtium-config refuses a name another look has, and offers to rename.

On the command line, `vtium-config look set NAME --name NEW` renames it.

**Hero shot:** the Looks tab at 80×25, with the look under its new name.

No case covers this task yet. Its card adds `looks/rename-a-look.case`.

## How do I change the fonts of a font set?

For a change to one look, the person opens its card and chooses `[e] Edit set`. A shared set, a set named at the top of vtium.conf, or a packaged set opens as a copy. Keeping the edit assigns the copy to this look. Ctrl+Z takes back both changes at once. A personal set used only by this look changes in place.

To change a personal set for every look that uses it, the person opens the set and chooses `[e] Edit roles`. Editing a packaged set here makes an unassigned copy.

The form names each font by its job, such as Bold, Symbols and icons, Emoji, or Fallback. The person changes a role and presses Enter on the last row to keep the edit.

Box drawing, Block elements, Braille, Sextants, Octants, and Legacy computing each have a separate drawing choice. The person can inherit the default, use the font set, use vtium's sprites, or choose Auto for sprites where fonts lack a character. None shows the missing character marker for every character in that group, even when a font has it. Inherited clears that choice. The order of the fonts stays the same.

For example, `vtium-config edit-frit desk --glyph-source-box sprites` uses vtium's own shapes for box drawing in the set desk (every screen rule 9).

**Hero shot:** the font set's form at 80×25, with the new font in its role.

The case `looks/change-the-fonts-of-a-font-set.case` covers a personal set.

## How do I give a look a color scheme?

The person opens the look's card and sets its color scheme. To make a scheme of their own, they copy a scheme with c, open the copy with e, and change its colors in the scheme's editor. Each change is one change that is not saved.

On the command line, `vtium-config look set NAME --palette SCHEME` sets the scheme, and `vtium-config scheme` makes and changes one (every screen rule 9).

**Hero shot:** the look's card at 80×25, with its color scheme set and the preview drawing the scheme's colors.

No case covers this task yet. Its card adds `looks/give-a-look-a-color-scheme.case`.

## How do I undo a change?

The person makes a change, such as a look's size, and presses Ctrl+Z. The change goes, and the top row counts one change fewer. Ctrl+Y makes the change again. Ctrl+Z works on every screen, a card included.

On the command line, `vtium-config undo` takes back the last change to the draft, from either the TUI or a command (every screen rule 9).

**Hero shot:** the look's card at 80×25 after Ctrl+Z, with the size as it was and the top row's count lower by one.

No case covers this task yet. Its card adds `looks/undo-a-change.case`.
