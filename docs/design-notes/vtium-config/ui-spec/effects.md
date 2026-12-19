# Effects

An effect is a filter that changes how a look draws its picture, such as an amber tint. A vtlook is the file that lists the effects a look uses, in their order. This page holds the tasks in which a person gives a look its effects, checks them and tries them. The [rules on every screen](every-screen.md) hold in each task.

The tasks below are the steering session's calls on the questions of [Gaps in today's flow](gaps.md#effects), marked "steering's call (override)" there. Each waits for the maintainer's approval (ADR-1519 D2). Each names its hero shot, the screen and size where the task ends (ADR-1521 D10).

## What a look's card calls its effects

A look's card names its vtlook on a line labelled Effects, the word the person uses. The line's value is the vtlook's name, such as amber. The configuration's key stays `vtlook`, as vtium's dictionary of terms names it.

vtium-config shows a vtlook's effects, and it does not make or change a vtlook. A person who wants a vtlook of their own writes the file, as the Effects tab's help says.

## How do I give a look an effect, such as an amber tint?

The person opens plain's card on the Looks tab and sets Effects to amber. The change is one change that is not saved. They press Ctrl+S, and Ctrl+S again to confirm. When the console draws plain, vtium's banner counts down, and the person presses k.

**Hero shot:** plain's card at 80×25, with Effects set to amber, after Save.

The card for this task rewrites `effects/give-a-look-a-vtlook.case`. Its step 3 becomes "Set Effects to amber.", and the Escape of step 4 leaves.

## How do I give a look an effect on the command line?

The person is at the shell and runs `vtium-config look set plain --vtlook amber`, then `vtium-config install`. It is the same change as the task above, through the same code (every screen rule 9).

**Hero shot:** the shell at 80×25 after the install.

The card for this task rewrites `effects/give-a-look-a-vtlook-on-the-command-line.case`, whose step 1, "Press q to quit.", leaves.

## Which effect does a terminal show?

The person goes to the Flow tab and opens console's card. Under a heading of its own, the card draws what the terminal draws as one chain, such as `mono → warm → Virtual-1`. The chain is not a field (every screen rule 14).

**Hero shot:** console's card at 80×25, with the chain under its heading.

`effects/check-which-effect-a-terminal-shows.case` keeps its steps. The card that builds rule 14 changes its checks, which read the chain as one line.

## How do I see an effect's filters?

The person goes to the Effects tab and highlights amber. The tab lists amber's filters in their order, each with its settings.

**Hero shot:** the Effects tab at 80×25, with amber highlighted and its filters listed.

No case covers this task yet. Its card adds `effects/see-an-effect-s-filters.case`.

## How do I take the effect off a look?

The person opens the look's card and sets Effects to none. The look then draws with no filter, as one change that is not saved.

On the command line, `vtium-config look set NAME --unset vtlook` makes the same change (every screen rule 9).

**Hero shot:** the look's card at 80×25, with Effects set to none.

No case covers this task yet. Its card adds `effects/take-the-effect-off-a-look.case`.

## How do I try an effect on the console before I save it?

The person sets Effects to amber on the look that the console draws, and presses u. Use tries the whole look, its effects included, so the console draws amber at once, and vtium's banner counts down. The person presses k to keep it for the session, or any other key to go back.

**Hero shot:** the console at 80×25 drawing amber, with vtium's banner across the top.

No case covers this task yet. Its card adds `effects/try-an-effect-before-saving.case`.
