# Fonts

vtium draws only the font files that batch.conf lists as active, beside its built-in font. This page holds the tasks in which a person finds, activates, previews and installs a font file, on the Fonts tab or at the shell. The [rules on every screen](every-screen.md) hold in each task.

The tasks below are the steering session's calls on the questions of [Gaps in today's flow](gaps.md#fonts), marked "steering's call (override)" there. They follow [Fonts and looks](fonts-and-looks.md), which the maintainer approved. Each names its hero shot, the screen and size where the task ends (ADR-1521 D10).

The Fonts tab opens on the fonts that can fill a look's text role, one line for each family, with the monospaced families first (decision 7 of [Fonts and looks](fonts-and-looks.md#decisions)). Each line gives the family's state in one word, the word the font picker gives it, and the sample under the list draws the highlighted family. The tree by file type is a choice of the tab's Show filter, All fonts by file type. It lists the symbol and emoji fonts, the fonts built into vtium and each file of a family. Enter on a family opens the font's card.

## The task that goes

`fonts/turn-on-use-with-allow-font-ops-off.case` goes, and no task takes its place. The case turned allow-font-ops on, restarted vtium and started vtium-config again, all before Use worked. Under every screen rule 4, allow-font-ops no longer stops Use, because a trial lasts only when the person presses `k` at the machine. The card that builds rule 4 removes the case, as ADR-1519 D3 asks.

## How do I activate a font file and install only that change?

The person goes to the Fonts tab and sets Show to All fonts by file type, because the task acts on a font file. They highlight wide by its name. The highlight opens the class of BDF and PCF fonts on the way, with no step of its own (every screen rule 13). The person presses Space, and wide becomes active as one change that is not saved. They press Ctrl+S, and Save's review says that the change writes batch.conf and leaves vtium.conf as it is. Ctrl+S confirms it.

**Hero shot:** the Fonts tab at 80×25 after Save, with wide marked active and the message row saying that the configuration is saved.

The card for this task rewrites `fonts/activate-a-font-file-and-install-it.case`. Its step 2 sets Show to All fonts by file type.

## Can the built-in font be turned off?

The person sets the Fonts tab's Show to All fonts by file type, where the fonts built into vtium are listed, and highlights vtium-builtin. The tab names the font on one line, whatever the console draws, and that line says whether the console draws it. The bar shows Space on that line, with a label that says Space explains why the font stays. The person presses Space, and the message row says "The built-in font cannot be turned off.", which the screen did not show before.

**Hero shot:** the Fonts tab at 80×25, with vtium-builtin highlighted and the message row's answer.

The card for this task rewrites `fonts/check-if-the-built-in-font-can-be-turned-off.case`. Its Given no longer gives the console another font. The macro refuse-builtin sets Show to All fonts by file type, highlights the font with no search, and ends at the Fonts tab. The strings editor gives the bar's label its words.

## How do I check what activating a font file would do?

The person is at the shell and runs `vtium-config activate ROOT/fonts/wide.bdf --dry-run`. The command prints what the draft's active fonts would gain, and changes nothing. No vtium-config is open when the task starts.

**Hero shot:** the shell at 80×25, with the command's output.

The card for this task rewrites `fonts/check-what-activating-a-font-file-would-do.case`, whose step 1, "Press q to quit.", leaves (every screen 7 in the gaps).

## How do I use a font file that is installed but not active?

The person is at the shell. They run `vtium-config activate ROOT/fonts/wide.bdf`, and then `vtium-config install`, which asks for root through sudo and runs vtium's trial. The person presses k in vtium's banner, and the console draws wide. The same task in the TUI is Space on the Fonts tab and Ctrl+S, the task above.

**Hero shot:** the console at 80×25 drawing wide after `k`.

The card for this task rewrites `fonts/use-a-font-file-that-is-not-active.case`, whose step 1, "Press q to quit.", leaves.

## How do I turn a font off?

The person highlights an active family on the Fonts tab, whose line reads "ready", and the bar offers `[Space] Deactivate`. The person presses Space. The family's files are no longer active, as one change that is not saved, and its line reads "turned off". A look that needs the font shows a problem until the person saves another choice.

On the command line, `vtium-config deactivate FILE` makes the same change.

**Hero shot:** the Fonts tab at 80×25, with the family marked turned off and the top row counting the change.

The card of the Fonts tab rewrites `fonts/turn-a-font-off.case` to the families' lines.

## How do I see what a font looks like?

The person highlights a font on the Fonts tab and presses p. vtium-config's own window shows a preview of the font. The preview changes nothing, on the console or in the configuration.

On the command line, `vtium-config preview` shows the same preview.

**Hero shot:** the Fonts tab at 100×30 with the font's preview, where the preview has room to show several lines of text.

No case covers this task yet. Its card adds `fonts/preview-a-font.case`.

## How do I find a font by its name?

The person presses Ctrl+F on the Fonts tab and types part of the font's name. The list shows the families that match. The person highlights one and acts on it, with Space or Enter. The filter then closes, and the highlight stays on that font in the whole list (every screen rule 12).

**Hero shot:** the Fonts tab at 80×25 after the search, with the whole list showing and the font highlighted.

The card of the Fonts tab rewrites `fonts/find-a-font-by-its-name.case` to the families' lines, whose state reads "not active", then "ready".

## How do I install a font file that the machine does not have yet?

The person has a font file in their home folder, and wants it in a look. They pick it for the look in the font picker, or with `[u] Use in a look` on the font's card in the Fonts tab. The font's state reads "in your home folder", so vtium-config asks one question: "Install CaskaydiaCove Nerd Font for everyone when you save?" The person presses y. The pick, the install for everyone and the activation of the font's files are one change that is not saved. Save then installs the files in the system's font folder, with sudo. The table "When the font is not ready" in [Fonts and looks](fonts-and-looks.md#how-do-i-switch-my-console-to-a-font-i-name) gives each state's cost.

To install the font without giving it to a look, the person opens the font's card and chooses Install for everyone under `[.] More`. It offers to install the font for everyone and activate it, as the question of a system font does today.

On the command line, `vtium-config fonts --install-system` does the same.

**Hero shot:** Save's review at 80×25, listing the font file that it installs in the system's font folder.

No case covers this task yet, because a case's fonts are all installed for everyone. The pick's tests in vtium-config-core cover the one change, and a case comes with a way for a case to place a font in the person's home folder.

## How do I use a font I find on the Fonts tab?

The person highlights wide on the Fonts tab and presses Enter. The font's card opens. It draws a sample, names the styles the family has, says its state in one sentence, such as "Not active: installed for everyone, and vtium does not draw it yet. A pick activates it.", and names the looks that use it. The person presses u, Use in a look. A list of the looks opens with the console's look first, marked "this console", and highlighted. The person presses Enter. The look uses wide, as one change that is not saved. The pick reuses a font set that holds wide or makes one, and activates wide's files, as [Fonts and looks](fonts-and-looks.md#what-vtium-config-does-behind-the-task) describes. The message row names the look and the font, and the card's state reads "Ready".

Under `[.] More`, the card keeps the rest. Files opens the family in the tree by file type, where each file shows its path, size and trust check, and Space acts on a single style. Install for everyone offers the install of a font in the person's home folder.

**Hero shot:** the font's card at 80×25 after the pick, with the sample, the state "Ready", the look that uses the font, and the message row naming the change.

The card of the Fonts tab adds `fonts/use-a-font-in-a-look.case`.
