# Fonts

vtium draws only the font files that batch.conf lists as active, beside its built-in font. This page holds the tasks in which a person finds, activates, previews and installs a font file, on the Fonts tab or at the shell. The [rules on every screen](every-screen.md) hold in each task.

The tasks below are the steering session's calls on the questions of [Gaps in today's flow](gaps.md#fonts), marked "steering's call (override)" there. They follow [Fonts and looks](fonts-and-looks.md), which the maintainer approved. Each names its hero shot, the screen and size where the task ends (ADR-1521 D10).

The Fonts tab lists every family the font helper describes, including families without printable ASCII (decision 7 of [Fonts and looks](fonts-and-looks.md#decisions)). The tab opens with the groups closed. Enter on the header cycles through Family, Writing system, Family → Writing system, and Writing system → Family, then returns to Family.

Family groups fonts by feature. The groups are Bitmap, Outline, Monospaced, Proportional, Nerd Fonts, Powerline, Color emoji, Box drawing, and Legacy computing. Writing system lists Latin first, then regions and Symbols and notation in alphabetical order. Highlighting a region shows its available scripts on the right. Opening it lists them in alphabetical order. Each family counts once per region. Under East Asia, CJK combines Han, Hangul, Hiragana, and Katakana, which also have individual groups. When the helper identifies no script, vtium-config checks the font’s character coverage for additional writing systems. Other holds fonts that still have no match.

In the two nested views, a file must match both the feature and the script. For example, Latin can appear under both Bitmap and Outline in Family → Writing system. In Writing system → Family, Bitmap and Outline can both appear under Latin. Both levels keep the order of their respective groups. A family appears in each group it matches. Empty groups stay out of the list.

Enter on a group opens or closes it in place. Opening a group closes any other group at the same level. Right opens a group or moves to its first row if the group is open. Left closes an open group. On a family or a closed subgroup, Left closes the parent group and moves to its heading.

Each family has its state beside its name and a sample under the list. Enter on a family opens its card. File types opens the tree of individual files, including fonts built into vtium. Home followed by Enter returns to the family list. In both views that start with Family, All families follows File types and precedes Hidden fonts. It lists each visible family once, monospaced families first, with no subgroups.

## The task that goes

`fonts/turn-on-use-with-allow-font-ops-off.case` goes, and no task takes its place. The case turned allow-font-ops on, restarted vtium and started vtium-config again, all before Use worked. Under every screen rule 4, allow-font-ops no longer stops Use, because a trial lasts only when the person presses `k` at the machine. The card that builds rule 4 removes the case, as ADR-1519 D3 asks.

## How do I activate a font file and install only that change?

The person opens File types in Fonts, because the task acts on a font file. They highlight wide by its name. The highlight opens the class of BDF and PCF fonts on the way, with no step of its own (every screen rule 13). The person presses Space, and wide becomes active as one change that is not saved. They press Ctrl+S, and Save's review says that the change writes batch.conf and leaves vtium.conf as it is. Ctrl+S confirms it.

**Hero shot:** the Fonts tab at 80×25 after Save, with wide marked active and the message row saying that the configuration is saved.

The card for this task rewrites `fonts/activate-a-font-file-and-install-it.case`. Step 2 opens File types.

## Can the built-in font be turned off?

The person opens File types in Fonts and highlights vtium-builtin under Built into vtium. The tab names the font on one line, whatever the console draws, and that line says whether the console draws it. The bar shows Space on that line, with a label that says Space explains why the font stays. The person presses Space, and the message row says "The built-in font cannot be turned off.", which the screen did not show before.

**Hero shot:** the Fonts tab at 80×25, with vtium-builtin highlighted and the message row's answer.

The card for this task rewrites `fonts/check-if-the-built-in-font-can-be-turned-off.case`. Its Given no longer gives the console another font. The macro refuse-builtin opens File types, highlights the font with no search, and ends at the Fonts tab. The strings editor gives the bar's label its words.

## How do I check what activating a font file would do?

The person is at the shell and runs `vtium-config activate ROOT/fonts/wide.bdf --dry-run`. The command prints what the draft's active fonts would gain, and changes nothing. No vtium-config is open when the task starts.

**Hero shot:** the shell at 80×25, with the command's output.

The card for this task rewrites `fonts/check-what-activating-a-font-file-would-do.case`, whose step 1, "Press q to quit.", leaves (every screen 7 in the gaps).

## How do I use a font file that is installed but not active?

The person is at the shell. They run `vtium-config activate ROOT/fonts/wide.bdf`, and then `vtium-config install`, which asks for root through sudo and runs vtium's trial. The person presses k in vtium's banner, and the console draws wide. The same task in the TUI is Space on the Fonts tab and Ctrl+S, the task above.

**Hero shot:** the console at 80×25 drawing wide after `k`.

The card for this task rewrites `fonts/use-a-font-file-that-is-not-active.case`, whose step 1, "Press q to quit.", leaves.

## How do I hide a family from the list?

In any view, the person presses h on a family. The family moves to Hidden fonts, a closed group below the list. End reaches the group. Enter opens it. On a family in the group, h or Enter shows the family in its usual place again. Show is the only action on a hidden family.

Each hidden family has a `hidden-font = FAMILY` line in the person's `vtium-config.conf`. The choice applies at once across drafts. A reserved family stays visible and its facts explain where to edit the reservation. By default, `always-show-font = @shipped` reserves the families of the files that a fresh installation activates. Each additional line names one family. An empty value on its own reserves none. Without the key, the shipped families stay visible. The font's activation, the font sets and the file tree stay as they were.

## How do I turn a font off?

The person highlights an active family on the Fonts tab, whose line reads "active", and the bar offers `[Space] Deactivate`. The person presses Space. The family's files are no longer active, as one change that is not saved, and its line reads "turned off". A look that needs the font shows a problem until the person saves another choice.

On the command line, `vtium-config deactivate FILE` makes the same change.

**Hero shot:** the Fonts tab at 80×25, with the family marked turned off and the top row counting the change.

The card of the Fonts tab rewrites `fonts/turn-a-font-off.case` to the families' lines.

## How do I see what a font looks like?

The person opens Europe → Greek → Outline and highlights a family that covers Greek and Latin. The sample shows Greek. Opening Outline → Europe → Greek gives the same result. In a feature group such as Box drawing, the sample shows the corresponding characters.

The person presses `s` in the list or on the family’s card to switch between the group sample and the terminal sample. The terminal sample includes Latin letters, code, and box drawing. File types, All families, and search results start with the terminal sample. There, `s` shows characters from the selected font. In the list, `p` switches between the sample and a picture of the console. Neither key changes the console or the draft.

The Fonts tab leaves out missing characters. The command `vtium-config preview FONT` marks them.

**Hero shot:** the Fonts tab at 100×30 with the font's preview, where the preview has room to show several lines of text.

No case covers this task yet. Its card adds `fonts/preview-a-font.case`.

## How do I find a font by its name?

The person presses Ctrl+F on the Fonts tab and types part of the font's name. The search checks family and file names across all groups. Each family appears once, even when it covers several scripts. Hidden matches stay in Hidden fonts. The person highlights one and acts on it, with Space or Enter. The filter then closes, and the highlight stays on that font in the whole list (every screen rule 12).

**Hero shot:** the Fonts tab at 80×25 after the search, with the whole list showing and the font highlighted.

The card of the Fonts tab rewrites `fonts/find-a-font-by-its-name.case` to the families' lines, whose state reads "system", then "active".

## How do I install a font file that the machine does not have yet?

The person has a font file in their home folder, and wants it in a look. On the Fonts tab, they open the font's card and choose `[u] Use in a look`. The font's state reads "user", so vtium-config asks one question: "Install CaskaydiaCove Nerd Font for everyone when you save?" The person presses y. The pick, the install for everyone and the activation of the font's files are one change that is not saved. Save then installs the files in the system's font folder, with sudo. The table "When the font is not ready" in [Fonts and looks](fonts-and-looks.md#how-do-i-switch-my-console-to-a-font-i-name) gives each state's cost.

To install the font without giving it to a look, the person opens the font's card and presses f, Files, then Enter on the font's file. It offers to install the font for everyone and activate it, as the question of a system font does today.

On the command line, `vtium-config fonts --install-system` does the same.

**Hero shot:** Save's review at 80×25, listing the font file that it installs in the system's font folder.

No case covers this task yet, because a case's fonts are all installed for everyone. The pick's tests in vtium-config-core cover the one change, and a case comes with a way for a case to place a font in the person's home folder.

## How do I use a font I find on the Fonts tab?

The person highlights wide on the Fonts tab and presses Enter. The regular face covers every printable ASCII character, so the card offers Use in a look. The card shows a sample, the styles, and the looks that use the family. The state reads "System font. Use in a look activates it." The person presses u, Use in a look. A list of the looks opens with the console's look first, marked "this console", and highlighted. The person presses Enter. The look uses wide, as one change that is not saved. The pick reuses a font set that holds wide or makes one, and activates wide's files, as [Fonts and looks](fonts-and-looks.md#what-vtium-config-does-behind-the-task) describes. The message row names the look and the font, and the card's state reads "Active in vtium".

The card keeps the rest one key away. `[f] Files` opens the family in the tree by file type, where each file shows its path, size and trust check. There Space acts on a single style, and Enter on a font in the person's home folder offers Install for everyone.

**Hero shot:** the font's card at 80×25 after the pick, with the sample, the state "Ready", the look that uses the font, and the message row naming the change.

The card of the Fonts tab adds `fonts/use-a-font-in-a-look.case`.
