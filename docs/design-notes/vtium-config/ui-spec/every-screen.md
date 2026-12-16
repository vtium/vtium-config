# Rules on every screen

These rules hold on every screen of vtium-config's TUI. Each task of the spec relies on them and does not repeat them. A rule that holds only on one family's tabs sits on that family's page, as the Flow tab's rule does on [Displays and keyboards](heads-and-rules.md).

The maintainer set these rules on 2026-12-16, as guidelines for the whole TUI. [Gaps in today's flow](gaps.md) marks each question that a rule settles.

## The rules

1. **Ctrl+S saves from any screen.** The person presses Ctrl+S wherever they are: on a tab, a card, a form, a font's line or a Settings group. No Escape comes first.
2. **Save always saves.** Ctrl+S saves even when nothing changed since the last save. vtium-config never answers that the configuration is saved already.
3. **Save writes what vtium-config shows.** When vtium.conf changed outside vtium-config, Save installs the configuration that vtium-config shows in its place. Save asks nothing about the change on disk. History keeps the file that Save replaced as a snapshot, so the person can restore it.
4. **The person can always quit without saving.** q, or File › Quit, quits from any screen where q is not typed into a field, with no Escape first. When changes are not saved, vtium-config asks once, on one line whose three choices each say what they do: `[s] Save and quit`, `[q] Quit and discard` and `[Esc] Go back`. Quit and discard drops the changes that are not saved, so the draft is the installed file again. The card that builds this rule writes the line's words, and keeps the three choices and their keys.
5. **New gives what it makes a default name.** A new look, font set, color scheme or display group has a name from the moment New makes it, such as new-look or display-group-1. The person keeps that name or types another. Typing replaces the default name whole, so no step erases it. When the name the person keeps belongs to another of the same kind, vtium-config says so and offers to rename. Save checks the names the same way before it saves.
6. **Keep is Save.** When vtium-config tries a look on the console and asks "Keep this look?", Keep gives the look to the console's display group and saves at once. Keep opens no review that asks a second time. Esc, any other key or the end of the countdown puts the console back, and nothing is saved.
7. **Save and Use are two actions.** Save stores the configuration: it installs the draft as vtium.conf, with every look, font set and setting in it. Use applies a look, so the console draws the look at once. Saving a look gives it to no display group, and using a look saves nothing until Keep. Each action has a label of its own, and no label names one action for the other. [Looks](looks.md#saving-a-look-and-using-a-look) says which key is Use.

## Records these rules change

Three rules differ from decisions that vtium-config's records hold today. The card that builds each rule amends the record first, as the root AGENTS.md asks in "The record comes first".

- Rule 3 replaces the screen for a file changed on disk, with its choices Update, Overwrite and Revert, which ADR-1403 D8 describes under "When the installed file changed on disk".
- Rule 4 drops the changes that are not saved when the person quits. ADR-1403 D11's note of 2026-11-29 has the draft keep them.
- Rule 6 has Keep save at once. ADR-1201 D4's note of 2026-11-29 and ADR-1403 D8's note of the same day have Keep open Save's review.

## What changes in the cases

Each rule changes the steps of the acceptance test cases below, under `crates/vtium-config/tests/acceptance/`. The first card for a rule rewrites these cases in its first commit and watches them fail, as ADR-1519 D3 asks. A rule that no case covers today gets a new case in its card's first commit. No case changes in this page's commit.

| Rule | Cases whose steps change | Steps |
|---|---|---|
| 1 | effects/give-a-look-a-vtlook, fonts/activate-a-font-file-and-install-it, fonts/turn-on-use-with-allow-font-ops-off, looks/choose-the-pointer-theme-of-each-look, looks/let-programs-resize-the-console-s-grid, looks/make-a-font-set-from-a-font-for-each-role, looks/make-a-look-and-use-it-on-the-console | The Escape before Ctrl+S leaves: steps 4, 5, 7, 7, 4, 12 and 13. |
| 2 | none today | A new case presses Ctrl+S with nothing changed and checks that Save installs. |
| 3 | none today | A new case changes vtium.conf outside vtium-config, presses Ctrl+S, and checks that the installed file is what vtium-config showed and that History lists the replaced file. |
| 4 | looks/use-a-bigger-font-on-the-console, heads-and-rules/set-up-a-private-kiosk-with-two-screens, install-and-restore/leave-after-using-a-look-without-saving, install-and-restore/save-on-quit-and-install-from-the-command-line, looks/let-programs-resize-the-console-s-grid | The Escape before q leaves, and the second q becomes a choice of the three: steps 8 to 10, 12 and 13, 11 and 12, 13 to 15, and 12 and 13. Quit and discard leaves nothing in the draft, so the checks after the quit change too. use-a-bigger-font-on-the-console and save-on-quit-and-install-from-the-command-line install the draft from the shell after the quit, so their tasks wait for install-and-restore 5 in [the gaps](gaps.md#installing-and-putting-back). |
| 5 | install-and-restore/leave-after-using-a-look-without-saving, install-and-restore/save-on-quit-and-install-from-the-command-line, looks/create-a-new-look, looks/make-a-look-and-use-it-on-the-console, looks/use-a-bigger-font-on-the-console, looks/use-a-look-that-no-terminal-uses, looks/use-a-whole-look-on-the-console | "3. Erase the name." leaves each case. looks/make-a-font-set-from-a-font-for-each-role keeps its steps, and its Name line shows a default name in place of a hint. A new case types a name that another look has and checks that vtium-config offers to rename. |
| 6 | looks/use-a-look-that-no-terminal-uses, install-and-restore/leave-after-using-a-look-without-saving | In the first, Enter on "Keep this look?" saves, so steps 11 to 13 become one step. In the second, the person leaves the look unkept with Esc at the question, so steps 9 and 10 become one step. The intro of looks/use-a-whole-look-on-the-console says that Enter opens Save's review, and its steps stay. |
| 7 | none | The rule fixes the labels. No case's steps change. |

The Flow tab's rule on [Displays and keyboards](heads-and-rules.md#rules-on-the-flow-tab) changes heads-and-rules/set-up-a-private-kiosk-with-two-screens: steps 12 to 14 quit vtium-config and run `vtium-config set policy closed`, and become a step on the Flow tab.

In all, rule 1 changes 7 cases, rule 4 changes 5, rule 5 changes 7, rule 6 changes 2, and the Flow tab's rule changes 1. Rules 2, 3 and 5 add 3 cases.

## References

- [ADR-1519](../../../architecture/project/ADR-1519-vtium-config-s-interface-work-is-acceptance-test-driven-a-ui-spec-states-each-task-in-a-person-s-words-an-acceptance-test-case-encodes-it-and-fails-first-and-a-card-makes-it-pass.md) D3 and D5: the page of rules on every screen, and the card's first commit that rewrites a case.
- [The UI spec](index.md): how a task is written and approved.
