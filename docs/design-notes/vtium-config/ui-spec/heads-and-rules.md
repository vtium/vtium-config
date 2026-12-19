# Displays and keyboards

This page holds the tasks in which a person shows terminals on displays and types into them, on the Flow tab. A route is the Flow tab's link from an input device to a display group to a display. A display group is one terminal, with its VT and its look, that one or more displays show. The [rules on every screen](every-screen.md) hold in each task.

The kiosk task below is a draft from the maintainer's guidelines of 2026-12-16. The others are the steering session's calls on the questions of [Gaps in today's flow](gaps.md#displays-and-keyboards), marked "steering's call (override)" there. Each task waits for the maintainer's approval (ADR-1519 D2). Each names its hero shot, the screen and size where the task ends (ADR-1521 D10).

## Rules on the Flow tab

1. **A task on the Flow tab stays in the TUI.** Every step that a route needs happens on the Flow tab, the policy included. The policy says what vtium does with an input device that no rule names. No task quits vtium-config to run a command and then opens it again.
2. **One step picks a part** (steering's call, override). A click on a display or an input device in PARTS picks it, as Space on the highlighted part does. So "Pick HDMI-A-1." is one step.
3. **Each thing has a name of its own** (steering's call, override). The template that adds a display to PARTS is named Add display, so no step finds it by keys alone.

The maintainer set rule 1 on 2026-12-16. Today the Flow tab's CONFIGURATION line only shows the policy, in words from `crates/vtium-config-tab-flow/src/words.rs`, and no key changes it there. The card that builds the rule adds a way to set the policy on that line. It also adds the line's node to ADR-1403's interface tree and its key to the key table.

The live trial of a route, on `p` in NEW ROUTE, is Use under every screen rule 4. A route reaches other display groups, so its trial asks for root through sudo. A route that the person confirms in vtium's banner stays in the running session until they log out, and becomes a change that is not saved.

## How do I show a terminal on a display, and type into it from a keyboard?

The person starts on the Flow tab. They pick HDMI-A-1 and USB Keyboard, each in one step, and add a route. vtium-config gives the route's display group a default name, and the person keeps it.

**Hero shot:** the Flow tab at 80×25, with the new route drawn from USB Keyboard to its display group to HDMI-A-1.

The card for this task rewrites `heads-and-rules/show-a-terminal-on-a-display.case`, whose Highlight and Space become one Pick for each part.

## How do I show one terminal on two displays?

The person picks HDMI-A-1, DP-1 and USB Keyboard on the Flow tab, and adds a route. Both displays show the route's terminal, and the keyboard types into it.

**Hero shot:** the Flow tab at 80×25, with one display group drawn to both displays.

The card for this task rewrites `heads-and-rules/show-two-displays-in-one-terminal.case`, whose Highlight and Space become one Pick for each part.

## How do I show a terminal on a display that reports no EDID?

The person picks DVI-I-1 on the Flow tab. vtium-config cannot pick a display that reports no EDID on a card with no path, so it says so. On the same line it offers All displays in the display's place, and the person accepts. The person then picks USB Keyboard and adds the route.

**Hero shot:** the Flow tab at 80×25, with the route drawn from USB Keyboard to All displays.

The card for this task rewrites `heads-and-rules/show-a-terminal-on-a-display-that-reports-no-edid.case`. Its steps 4 to 8, which moved to the template by keys and added All displays through ADD A DISPLAY, become one step that accepts the offer.

## How do I set up a private kiosk with two screens, each with its own keyboard?

The person starts on the Flow tab. They pick HDMI-A-1 and Left keyboard, and add a route. vtium-config gives the route's display group a default name, display-group-1, and the person keeps it. They pick DP-1 and Right keyboard, and add a second route, display-group-2.

The Flow tab's CONFIGURATION line shows the policy as open. The person sets the policy to closed on that line, so vtium ignores any keyboard that no rule names. They press Ctrl+S to save. On a vtium that runs as one process, the check finds one problem in two display groups under the closed policy, so Save asks "Save anyway, with 1 problem?" first (every screen rule 19), and the person answers y. Visitor keyboard then types into neither terminal.

The keys that set the policy are for the card to choose.

**Hero shot:** the Flow tab at 80×25 after Save, with two routes and the CONFIGURATION line reading closed.

The card for this task rewrites `heads-and-rules/set-up-a-private-kiosk-with-two-screens.case`. Its Given drops `terminal 100x40` (every screen rule 13).

## How do I give a display a label of my own?

The person opens HDMI-A-1's card on the Flow tab. The Label line shows empty, and the bar offers Enter to add one. The person chooses Label, types Left screen and presses Enter. The label is one change that is not saved, and the Flow tab shows Left screen in place of HDMI-A-1.

On the command line, `vtium-config label` sets the same label (every screen rule 9).

**Hero shot:** the Flow tab at 80×25, with the display named Left screen.

The card for this task rewrites `heads-and-rules/label-a-display.case`, whose Escape of step 6 leaves.

## How do I give a keyboard a label of my own?

The person opens Left keyboard's card on the Flow tab, and labels it as the task above labels a display.

**Hero shot:** the Flow tab at 80×25, with the keyboard under its label.

No case covers this task yet. Its card adds `heads-and-rules/label-a-keyboard.case`.

## How do I change the parts of a route?

The person opens a display group's card and presses e. The route goes back to NEW ROUTE with its parts picked. The person picks another display, and adds the route again. The change is one change that is not saved.

On the command line, `vtium-config route set` makes the same change (every screen rule 9).

**Hero shot:** the Flow tab at 80×25, with the route drawn to its new display.

No case covers this task yet. Its card adds `heads-and-rules/change-the-parts-of-a-route.case`.

## How do I remove a route?

The person highlights a display group on the Flow tab and removes its route. vtium-config asks once and names the displays and input devices that lose their terminal. The display group and its rules leave the configuration as one change that is not saved.

On the command line, `vtium-config route rm` makes the same change (every screen rule 9).

**Hero shot:** the Flow tab at 80×25 after the removal, with the parts back in PARTS.

No case covers this task yet. Its card adds `heads-and-rules/remove-a-route.case`. The card chooses the key and adds it to ADR-1403's key table.

## How do I rename a display group?

The person opens the display group's card, chooses Name and types the new name. Each rule that sent a part to the old name sends it to the new one, as one change.

On the command line, `vtium-config display-group set NAME --name NEW` makes the same change.

**Hero shot:** the display group's card at 80×25, under its new name.

No case covers this task yet. Its card adds `heads-and-rules/rename-a-display-group.case`.

## How do I try a route before I add it?

The person picks a display and a keyboard in NEW ROUTE and presses p. Use of a route reaches other display groups, so vtium-config asks for root through sudo. vtium then draws the route, and its banner counts down on the route's displays. The person presses k. The route stays in the running session until they log out, and vtium-config counts it as a change that is not saved.

On the command line, `vtium-config route use` runs the same trial (every screen rule 9).

**Hero shot:** the route's display at 80×25, with vtium's banner across the top.

No case covers this task yet. Its card adds `heads-and-rules/try-a-route-before-adding-it.case`.
