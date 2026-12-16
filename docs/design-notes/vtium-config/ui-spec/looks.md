# Looks

A look is a [look NAME] section of vtium.conf: the font set, size, color scheme, pointer theme and vtlook that a display group draws with. This page holds the tasks in which a person makes, saves and uses a look. The [rules on every screen](every-screen.md) hold in each task.

The tasks below are drafts from the maintainer's guidelines of 2026-12-16, and each waits for the maintainer's approval (ADR-1519 D2). The guidelines speak to these tasks only, and the maintainer writes the family's other tasks. [Gaps in today's flow](gaps.md#looks) lists the questions still open for them.

## Saving a look and using a look

Save and Use are two actions with labels of their own. Save, on Ctrl+S, stores the look in vtium.conf with the rest of the configuration. A saved look changes no display until a display group names it.

Use is `u` on the Looks tab, on the highlighted look in the list or on the open look's card. Use applies the look to the running session at once, and vtium's banner counts down while the person decides (every screen rule 4). `k` in the banner confirms the look, so the console keeps drawing it. The configuration then gives the look to the console's display group, as one change that is not saved. Giving a look to a display group on the Flow tab, by setting the group's Look, changes the configuration and applies nothing. It is not Use.

## How do I create a new look?

The person starts on the Looks tab and chooses New. vtium-config makes a look under a default name, the first free one of new-look, new-look-2 and on, and opens its card on the name. The person types the look's name, Monoid-Nerd, which replaces new-look, and presses Enter. Enter with nothing typed keeps new-look. When another look has the typed name, vtium-config says so and offers to rename the look.

The person then sets the look's font set and size on the card. The look is in the draft from the moment New makes it, and the top row counts it as not saved. The look is not saved yet, and saving it is the next task.

The card for this task rewrites `looks/create-a-new-look.case`.

## How do I save a look without using it?

The person is on the look's card, or anywhere else in vtium-config, and presses Ctrl+S. Save stores the look in vtium.conf. No display group names the look, so the console draws as it did before. When two looks share a name, Save says so and offers to rename one before it saves.

No case covers this task yet. Its card adds one.

## I want to use a look that no terminal uses yet.

The person highlights the look on the Looks tab, or opens its card, and presses u. The console draws the look at once, and vtium's banner counts down across the top of the display.

The person presses k in the banner. The console keeps the look, and vtium-config counts one change that is not saved: "The look of display group console changed to big." vtium-config asks nothing of its own. Any other key in the banner, or the end of the countdown, puts the console back as it was, and the configuration does not change.

The person then presses Ctrl+S. Save's review lists the look's change with any other change that is not saved, and Ctrl+S confirms it. Save's install runs vtium's live trial as every install does today, which installing and putting back 11 in the gaps asks about.

The card for this task rewrites `looks/use-a-look-that-no-terminal-uses.case`. The steps of `looks/use-a-whole-look-on-the-console.case` and `looks/try-a-size-of-a-look-on-the-console.case` end with a key that puts the console back, which the person now presses in vtium's banner, so their checks change too.
