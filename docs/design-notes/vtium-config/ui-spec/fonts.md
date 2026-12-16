# Fonts

vtium draws only the font files that batch.conf lists as active, beside its built-in font. This page holds the tasks in which a person finds, activates, previews and installs a font file, on the Fonts tab or at the shell. The [rules on every screen](every-screen.md) hold in each task.

The tasks below are the steering session's calls on the questions of [Gaps in today's flow](gaps.md#fonts), marked "steering's call (override)" there. Each waits for the maintainer's approval (ADR-1519 D2). Each names its hero shot, the screen and size where the task ends (ADR-1521 D10).

## The task that goes

`fonts/turn-on-use-with-allow-font-ops-off.case` goes, and no task takes its place. The case turned allow-font-ops on, restarted vtium and started vtium-config again, all before Use worked. Under every screen rule 4, allow-font-ops no longer stops Use, because a trial lasts only when the person presses `k` at the machine. The card that builds rule 4 removes the case, as ADR-1519 D3 asks.

## How do I activate a font file and install only that change?

The person goes to the Fonts tab and highlights wide by its name. The highlight opens the class of BDF and PCF fonts on the way, with no step of its own (every screen rule 13). The person presses Space, and wide becomes active as one change that is not saved. They press Ctrl+S, and Save's review says that the change writes batch.conf and leaves vtium.conf as it is. Ctrl+S confirms it.

**Hero shot:** the Fonts tab at 80×25 after Save, with wide marked active and the message row saying that the configuration is saved.

The card for this task rewrites `fonts/activate-a-font-file-and-install-it.case`. Step 2, "Choose BDF and PCF fonts.", leaves, and so does the Escape of step 5.

## Can the built-in font be turned off?

The person highlights vtium-builtin on the Fonts tab. The tab names the font on one line, whatever the console draws, and that line says whether the console draws it. The bar shows Space on that line, with a label that says Space explains why the font stays. The person presses Space, and the message row says "The built-in font cannot be turned off.", which the screen did not show before.

**Hero shot:** the Fonts tab at 80×25, with vtium-builtin highlighted and the message row's answer.

The card for this task rewrites `fonts/check-if-the-built-in-font-can-be-turned-off.case`. Its Given no longer gives the console another font, and the macro refuse-builtin highlights the font with no search, and ends at the Fonts tab. The strings editor gives the bar's label its words.

## How do I check what activating a font file would do?

The person is at the shell and runs `vtium-config activate ROOT/fonts/wide.bdf --dry-run`. The command prints what the draft's active fonts would gain, and changes nothing. No vtium-config is open when the task starts.

**Hero shot:** the shell at 80×25, with the command's output.

The card for this task rewrites `fonts/check-what-activating-a-font-file-would-do.case`, whose step 1, "Press q to quit.", leaves (every screen 7 in the gaps).

## How do I use a font file that is installed but not active?

The person is at the shell. They run `vtium-config activate ROOT/fonts/wide.bdf`, and then `vtium-config install`, which asks for root through sudo and runs vtium's trial. The person presses k in vtium's banner, and the console draws wide. The same task in the TUI is Space on the Fonts tab and Ctrl+S, the task above.

**Hero shot:** the console at 80×25 drawing wide after `k`.

The card for this task rewrites `fonts/use-a-font-file-that-is-not-active.case`, whose step 1, "Press q to quit.", leaves.

## How do I turn a font off?

The person highlights an active font file on the Fonts tab, and the bar offers `[Space] Deactivate`. The person presses Space. The font is no longer active, as one change that is not saved. A look that needs the font shows a problem until the person saves another choice.

On the command line, `vtium-config deactivate FILE` makes the same change.

**Hero shot:** the Fonts tab at 80×25, with the font marked not active and the top row counting the change.

No case covers this task yet. Its card adds `fonts/turn-a-font-off.case`.

## How do I see what a font looks like?

The person highlights a font on the Fonts tab and presses p. vtium-config's own window shows a preview of the font. The preview changes nothing, on the console or in the configuration.

On the command line, `vtium-config preview` shows the same preview.

**Hero shot:** the Fonts tab at 100×30 with the font's preview, where the preview has room to show several lines of text.

No case covers this task yet. Its card adds `fonts/preview-a-font.case`.

## How do I find a font by its name?

The person presses Ctrl+F on the Fonts tab and types part of the font's name. The list shows the fonts that match. The person highlights one and acts on it, with Space or Enter. The filter then closes, and the highlight stays on that font in the whole list (every screen rule 12).

**Hero shot:** the Fonts tab at 80×25 after the search, with the whole list showing and the font highlighted.

No case covers this task yet. Its card adds `fonts/find-a-font-by-its-name.case`.

## How do I install a font file that the machine does not have yet?

The person has a font file in their home folder. On the Fonts tab they highlight it and press Enter, which offers to install it for everyone and activate it. The person chooses that, and Save then installs the file in the system's font folder, with sudo.

On the command line, `vtium-config fonts --install-system` does the same.

**Hero shot:** Save's review at 80×25, listing the font file that it installs in the system's font folder.

No case covers this task yet. Its card adds `fonts/install-a-font-file-for-everyone.case`.
