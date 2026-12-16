# Installing and putting back

This page holds the tasks in which a person saves a configuration, leaves vtium-config, and puts back an earlier vtium.conf. Save checks the draft and installs it as /etc/vtium/vtium.conf, with the font sets and fonts it changes. The [rules on every screen](every-screen.md) hold in each task.

The tasks below are drafts from the maintainer's guidelines of 2026-12-16, and each waits for the maintainer's approval (ADR-1519 D2). The guidelines speak to these tasks only, and the maintainer writes the family's other tasks. [Gaps in today's flow](gaps.md#installing-and-putting-back) lists the questions still open for them.

## How do I save when vtium.conf changed outside vtium-config?

The person has vtium-config open, and edits /etc/vtium/vtium.conf in another editor. The edit may break the file. Back in vtium-config, the person presses Ctrl+S from the screen they are on.

Save installs the configuration that vtium-config shows, in place of the edited file, and asks nothing about the edit. History keeps the file that Save replaced as a snapshot. The person can restore that snapshot from File › History.

No case covers this task yet. Its card adds one.

## How do I leave vtium-config after using a look without saving it yet?

The person makes a look on the Looks tab and presses u, so the console draws it and vtium-config asks "Keep this look?". The person does not keep it: Esc puts the console back, and nothing is saved.

The new look is still a change that is not saved. The person presses q, and vtium-config asks once: `[s] Save and quit`, `[q] Quit and discard` or `[Esc] Go back`. The person presses q. vtium-config drops the changes that are not saved, so the draft is the installed file again, and quits. The console keeps the configuration it ran before.

The card for this task rewrites `install-and-restore/leave-after-using-a-look-without-saving.case`.

## How do I save my changes when I quit?

The person has changes that are not saved and presses q. vtium-config asks the same question as in the task above. The person presses s, and Save runs as Ctrl+S would. vtium-config quits once the save has gone through. Esc on the question goes back to the screen the person was on, and nothing changes.

The card for this task rewrites the first half of `install-and-restore/save-on-quit-and-install-from-the-command-line.case`. The second half installs from the shell a draft that the quit kept. Quit and discard keeps nothing in the draft, so that half waits for the maintainer's answer to install-and-restore 5 in the gaps.
