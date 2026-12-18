# Installing and putting back

This page holds the tasks in which a person saves a configuration, leaves vtium-config, and puts back an earlier vtium.conf. Save checks the draft and installs it as /etc/vtium/vtium.conf, with the font sets and fonts it changes. The [rules on every screen](every-screen.md) hold in each task.

The first three tasks below are drafts from the maintainer's guidelines of 2026-12-16. [Fonts and looks](fonts-and-looks.md) adds the next two: what Save's review shows, and a Save away from the console. The others are the steering session's calls on the questions of [Gaps in today's flow](gaps.md#installing-and-putting-back), marked "steering's call (override)" there. Each task waits for the maintainer's approval (ADR-1519 D2). Each names its hero shot, the screen and size where the task ends (ADR-1521 D10).

## How do I see what Save installs?

The person has made a look, given it a bigger size, given it to the console's display group and activated a font for it. They press Ctrl+S, and Save's review lists each change in their words, one line each, such as "The look big uses mono at 24 pt." and "Display group console uses big.". One line counts the activations, such as "1 font activation", and one line counts the files Save installs, such as "1 font set". Then come the problems, one sentence each, and the command Save runs under sudo (every screen rule 20).

The review keeps the rest behind `[w] Whole file`, which the bar shows or keeps behind `[.] More`. It shows vtium.conf whole, with each line Save adds or removes marked. Then it lists each activation and each file Save installs, one line each, with its path. `w` again goes back to the words.

The top row counts the changes as the person made them, one for each step that Ctrl+Z takes back. The font set and the activations that follow from a change count with it. A draft that a command left with changes counts each line of Save's review once ([Fonts and looks](fonts-and-looks.md#decisions), decision 9).

**Hero shot:** Save's review at 80×25, with the changes in words and the line that counts the activations.

No case covers this task yet. Its card adds `install-and-restore/see-what-save-installs.case`, and `install-and-restore/count-the-changes-a-command-left.case` for the top row's count of a draft that a command left.

## How do I save over ssh?

The person runs vtium-config over ssh, or in a tmux they attached over ssh, where no key of theirs reaches vtium's banner on the console. They make a change and press Ctrl+S twice. Save installs /etc/vtium with no trial, and leaves the running sessions as they are. Save's last line says that the next login on a VT takes the change ([Fonts and looks](fonts-and-looks.md#decisions), decision 2). The person logs out of the VT and logs in again, and the console draws the change.

vtium-config runs on a console of vtium when vtium gave its session the console, and, inside tmux, the tmux client was not attached over ssh. tmux or screen on the console runs on the console, since vtium reads `k` from its own keyboards. `vtium-config install` follows the same rule.

**Hero shot:** the screen after the save at 80×25, with the message row's line that the next login takes the change.

No case covers this task yet. Its card adds `install-and-restore/save-away-from-the-console.case`.

## How do I save when vtium.conf changed outside vtium-config?

The person has vtium-config open, and edits /etc/vtium/vtium.conf in another editor. The edit may break the file. Back in vtium-config, the person presses Ctrl+S from the screen they are on.

Save installs the configuration that vtium-config shows, in place of the edited file, and asks nothing about the edit. History keeps the file that Save replaced as a snapshot. The person can restore that snapshot from File › History.

**Hero shot:** Save's review at 80×25, listing what the install changes against the edited file.

No case covers this task yet. Its card adds `install-and-restore/save-over-a-vtium-conf-changed-elsewhere.case`.

## How do I leave vtium-config after using a look without saving it yet?

The person makes a look on the Looks tab and presses u. The console draws the look, and the person confirms it with k in vtium's banner. The configuration now gives the look to the console's display group, as one change that is not saved.

The person presses q. vtium-config asks once, and names each change on its own line, such as "The look of display group console changed to big." The choices are `[s] Save now`, `[q] Quit and discard` and `[Esc] Go back`. The person presses q, and vtium-config quits.

The console keeps drawing the look until the person logs out of that VT. /etc/vtium/vtium.conf stays as it was installed, and the draft holds no change. The next login starts with the installed look.

**Hero shot:** the quit question at 80×25, naming the look's change on its own line.

The card for this task rewrites `install-and-restore/leave-after-using-a-look-without-saving.case`.

## How do I save my changes when I quit?

The person has changes that are not saved and presses q. vtium-config asks the same question as in the task above. The person presses s, and Save's review opens as Ctrl+S opens it. vtium-config quits once the save has gone through. Esc on the question goes back to the screen the person was on, and nothing changes.

**Hero shot:** the shell at 80×25 after vtium-config quits, with the installed configuration in place.

The card for this task rewrites `install-and-restore/save-on-quit-and-install-from-the-command-line.case`. Its second half ran `vtium-config install` on a draft that the quit kept. After a quit the draft holds no change, so that half leaves the case, and the person saves on the way out.

## What happens when I save with nothing changed?

The person presses Ctrl+S with no change that is not saved. Save's review opens and says that the install writes the same configuration again. Ctrl+S confirms it, and the message row says that the configuration is saved.

**Hero shot:** Save's review at 80×25, with nothing changed.

No case covers this task yet. Its card adds `install-and-restore/save-with-nothing-changed.case`.

## What happens when I press Ctrl+C?

The person has two changes that are not saved and presses Ctrl+C. vtium-config stops at once and asks nothing (every screen rule 10). The console keeps what it draws. The person starts vtium-config again. It opens the installed configuration with the two changes, and the top row counts them as not saved. The person can save them or drop them.

**Hero shot:** the first screen at 80×25 after the new start, with the top row counting two changes that are not saved.

No case covers this task yet. Its card adds `install-and-restore/stop-with-ctrl-c.case`.

## What happens when I let the banner run out?

The person presses u on a look, and vtium's banner counts down. The person presses no key. When the countdown ends, the console goes back to what it drew before. vtium reports that the trial timed out, and vtium-config takes its change back. The message row says that the console went back because no key answered, and the top row counts no change.

**Hero shot:** the Looks tab at 80×25 after the countdown, with the message row's line about the trial that timed out.

No case covers this task yet. Its card adds `install-and-restore/let-a-trial-run-out.case`.

## I want to see whether an install replaced a vtium.conf that I can put back.

The person opens History from any screen, with the key that File's menu shows beside it. History lists the snapshots, newest first, and marks the newest one. The person presses Esc, and History closes with no menu left open (every screen rule 12).

**Hero shot:** History at 80×25, with its snapshots and the newest one marked.

The card for this task rewrites `install-and-restore/check-for-an-earlier-vtium-conf.case`. Alt-F and "Choose History." become one step, "Open History.". The card chooses History's key and adds it to ADR-1403's key table.

## How do I put back the vtium.conf I had before an install?

The person opens History and chooses the newest snapshot by that word. They choose Use this snapshot, which loads the snapshot into the draft as one change. They press Ctrl+S to save it again.

On the command line, `vtium-config restore` does the same.

**Hero shot:** the screen after Use this snapshot at 80×25, with the top row counting the change.

The card for this task rewrites `install-and-restore/put-back-the-vtium-conf-from-before-an-install.case`. Its step 6, Enter on the first line, becomes "Choose the newest snapshot.".

## How do I see what a snapshot would change?

The person highlights a snapshot in History and presses v. vtium-config shows what restoring it would change against the configuration it holds now.

On the command line, `vtium-config restore --dry-run` shows the same.

**Hero shot:** the snapshot's changes at 80×25.

No case covers this task yet. Its card adds `install-and-restore/see-what-a-snapshot-would-change.case`.

## How do I undo a restore?

The person restores a snapshot, and vtium-config says that Ctrl+Z undoes it. The person presses Ctrl+Z, and the configuration is as it was before the restore.

**Hero shot:** the screen after Ctrl+Z at 80×25, with the top row's count back as it was.

No case covers this task yet. Its card adds `install-and-restore/undo-a-restore.case`.

## How do I drop my changes and keep working?

The person chooses File › Revert to saved…. vtium-config asks once and names each change it drops. The person confirms, and the configuration is the installed file again. vtium-config stays open. Quit and discard drops the changes on the way out, and Revert to saved drops them while the person stays.

On the command line, `vtium-config revert` does the same.

**Hero shot:** the screen at 80×25 after the revert, with the top row counting no change.

No case covers this task yet. Its card adds `install-and-restore/drop-the-changes-and-keep-working.case`.
