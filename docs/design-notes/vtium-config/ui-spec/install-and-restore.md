# Installing and putting back

This page holds the tasks in which a person saves a configuration, leaves vtium-config, and puts back an earlier vtium.conf. Save checks the draft and installs it as /etc/vtium/vtium.conf, with the font sets and fonts it changes. The [rules on every screen](every-screen.md) hold in each task.

The tasks below are drafts from the maintainer's guidelines of 2026-12-16, and each waits for the maintainer's approval (ADR-1519 D2). The guidelines speak to these tasks only, and the maintainer writes the family's other tasks. [Gaps in today's flow](gaps.md#installing-and-putting-back) lists the questions still open for them.

## How do I save when vtium.conf changed outside vtium-config?

The person has vtium-config open, and edits /etc/vtium/vtium.conf in another editor. The edit may break the file. Back in vtium-config, the person presses Ctrl+S from the screen they are on.

Save installs the configuration that vtium-config shows, in place of the edited file, and asks nothing about the edit. History keeps the file that Save replaced as a snapshot. The person can restore that snapshot from File › History.

No case covers this task yet. Its card adds one.

## How do I leave vtium-config after using a look without saving it yet?

The person makes a look on the Looks tab and presses u. The console draws the look, and the person confirms it with k in vtium's banner. The configuration now gives the look to the console's display group, as one change that is not saved.

The person presses q. vtium-config asks once, and names each change on its own line, such as "The look of display group console changed to big." The choices are `[s] Save now`, `[q] Quit and discard` and `[Esc] Go back`. The person presses q, and vtium-config quits.

The console keeps drawing the look for the rest of its session. /etc/vtium/vtium.conf stays as it was installed, and the draft holds no change. A new session starts with the installed look.

The card for this task rewrites `install-and-restore/leave-after-using-a-look-without-saving.case`.

## How do I save my changes when I quit?

The person has changes that are not saved and presses q. vtium-config asks the same question as in the task above. The person presses s, and Save's review opens as Ctrl+S opens it. vtium-config quits once the save has gone through. Esc on the question goes back to the screen the person was on, and nothing changes.

The card for this task rewrites `install-and-restore/save-on-quit-and-install-from-the-command-line.case`. Its second half ran `vtium-config install` on a draft that the quit kept. After a quit the draft holds no change, so that half leaves the case, and the person saves on the way out.
