# Displays and keyboards

This page holds the tasks in which a person shows terminals on displays and types into them, on the Flow tab. A route is the Flow tab's link from an input device to a display group to a display. A display group is one terminal, with its VT and its look, that one or more displays show. The [rules on every screen](every-screen.md) hold in each task.

The tasks below are drafts from the maintainer's guidelines of 2026-12-16, and each waits for the maintainer's approval (ADR-1519 D2). The guidelines speak to these tasks only, and the maintainer writes the family's other tasks. [Gaps in today's flow](gaps.md#displays-and-keyboards) lists the questions still open for them.

## Rules on the Flow tab

1. **A task on the Flow tab stays in the TUI.** Every step that a route needs happens on the Flow tab, the policy included. The policy says what vtium does with an input device that no rule names. No task quits vtium-config to run a command and then opens it again.

The maintainer set this rule on 2026-12-16. Today the Flow tab's CONFIGURATION line only shows the policy, in words from `crates/vtium-config-tab-flow/src/words.rs`, and no key changes it there. The card that builds the rule adds a way to set the policy on that line. It also adds the line's node to ADR-1403's interface tree and its key to the key table.

The live trial of a route, on `p` in NEW ROUTE, is Use under every screen rule 4. A route that the person confirms in vtium's banner stays in the running session, and becomes a change that is not saved.

## How do I set up a private kiosk with two screens, each with its own keyboard?

The person starts on the Flow tab. They pick HDMI-A-1 and Left keyboard, and add a route. vtium-config gives the route's display group a default name, display-group-1, and the person keeps it. They pick DP-1 and Right keyboard, and add a second route, display-group-2.

The Flow tab's CONFIGURATION line shows the policy as open. The person sets the policy to closed on that line, so vtium ignores any keyboard that no rule names. They press Ctrl+S to save. Visitor keyboard then types into neither terminal.

The keys that set the policy are for the card to choose. How a part is picked, today with Highlight and then Space, is still open as heads-and-rules 4 in the gaps.

The card for this task rewrites `heads-and-rules/set-up-a-private-kiosk-with-two-screens.case`.
