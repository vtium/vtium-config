# Gaps in today's flow: a review of the acceptance test cases

The 30 acceptance test cases under `crates/vtium-config/tests/acceptance/` record how a person does each task with vtium-config's TUI today, detours included. This page reads them as a review of that flow, as ADR-1519 D4 asks. It sets each step's sentence beside the keys the step costs, and lists each detour as a question for the spec. The maintainer answers a question by its family and number, as in "looks 3: yes", and the answers become the tasks of each family's page.

The review changes no code and no case. A finding that shows on many screens is asked once, under [Rules on every screen](#rules-on-every-screen), and a family's row points to it.

The maintainer's guidelines of 2026-12-16 settle some of the questions. Each such row says **Settled** or **Partly settled**, and links the rule on [every-screen.md](every-screen.md) or on a family's page that settles it. Five rows, every screen 11 to 14 and installing and putting back 11, are questions the guidelines raise. The rules were renumbered when the maintainer's later statements replaced Keep with Use, and each row names the rule by its number today. [Questions still open](#questions-still-open) lists the rest by family.

## How to read a row

Each row names the case, the step's sentence as the case writes it, and the keys the step costs. The keys are the macro lines of the case's plan, or a command the step runs at the shell. The kind is one of the seven detours of ADR-1519 D4:

- **leaves a place:** a key pressed only so that the next key works, such as Escape before Ctrl+S.
- **state left behind:** a filter, a menu, a question or a change that stays after the step that needed it.
- **name dodged:** a precondition or a step chosen so that a label is found once.
- **passed through:** a tab, a group or a menu opened only on the way to another place.
- **cannot be told:** a step whose effect the screen does not set apart from what it showed before.
- **misreads as a field:** the field read takes a line as a label and its value, where a person would not.
- **comment explains:** a comment or a note in a case or a macro that says why a step is there.

A row of kind **other** is a detour outside the seven, such as a step the person's goal does not explain. A row of kind **two ways** notes two cases that do one task in different ways. A row of kind **no case** names a task that a family implies and no case encodes.

## How the review was made, and how to redo it

The use-case reader writes each case's plan. In `plan.tsv`, each `step` record holds the person's sentence, and the `macro`, `command`, `trial` and `console` records after it hold what the step costs:

```sh
cargo run -p vtium-use-cases --bin use-cases -- plan --out DIR
grep -E '^(step|offered|macro|command|trial|console|restart)' DIR/looks/create-a-new-look/plan.tsv
```

The stand-in runner then plays one family and keeps each case's folder, with the screen and the fields after each macro line:

```sh
cargo build -p vtium-font-helper
VTIUM_USE_CASE=looks/ cargo test -p vtium-config --test scenarios every_use_case
```

Each case's folder is `tmp/use-cases/FAMILY--CASE/` in cargo's build directory, which is `target/` unless cargo's `build-dir` names another. Under it, `debug-N/step-NNNN.txt` holds the screen and `step-NNNN.fields` the fields the player found, for the Nth run of vtium-config in the case. The runner plays `Set Live` before the case's first macro line, so `step-0002` follows the case's first macro line. A reader then goes through each case with its plan, its screens and its fields beside it, and writes a row for each detour.

This review is written by hand, with the commands above to redo it. The plan already sets each sentence beside its keys, so a tool would only print `plan.tsv` again. Four of the seven kinds need a reader to judge a screen or a sentence. They are a name dodged, a result that cannot be told, a line that misreads as a field, and a comment that explains a step. The review also goes stale by design: each family's spec rewrites its cases, and the detours leave with them. If the review has to run again after the cards land, a subcommand of `tools/use-cases` could flag two kinds from the kept screens alone. One is an Escape after which the next key was already offered on the screen before it. The other is a played macro that rests at a filter or a menu. That subcommand would be a card of its own.

## Rules on every screen

| # | Cases | Step | Keys | Kind | Question |
|---|---|---|---|---|---|
| 1 | choose-the-pointer-theme-of-each-look (7), let-programs-resize-the-console-s-grid (4), make-a-font-set-from-a-font-for-each-role (12), make-a-look-and-use-it-on-the-console (13), turn-on-use-with-allow-font-ops-off (7), give-a-look-a-vtlook (4) | "Press Esc." before "Press Ctrl-S to save." | `Escape`, then `Ctrl+S` | leaves a place | A look's card, a display group's card and a Settings group offer no `[Ctrl+S] Save`. Should Ctrl+S save from every screen, with no Escape first? **Settled** by every-screen.md [rule 2](every-screen.md#the-rules): Ctrl+S opens Save's review from any screen. |
| 2 | activate-a-font-file-and-install-it (5), use-a-look-that-no-terminal-uses (9), use-a-whole-look-on-the-console (9), leave-after-using-a-look-without-saving (7), use-a-bigger-font-on-the-console (8), let-programs-resize-the-console-s-grid (12), make-a-look-and-use-it-on-the-console (9), save-on-quit-and-install-from-the-command-line (9, 13) | "Press Esc." before a key the screen already offers | `Escape` | leaves a place | The next key is already on screen: `[Ctrl+S] Save` on a font's line, `[u] Use` and `[q] Quit` on a card's bar, and the tabs on the top row. try-a-size-of-a-look-on-the-console presses u on the card. Should a task press the key where it is offered, with no Escape first? **Partly settled** by every-screen.md [rule 2](every-screen.md#the-rules) for Ctrl+S and [rule 7](every-screen.md#the-rules) for q. Still open for u and the tabs. |
| 3 | seven cases, such as make-a-look-and-use-it-on-the-console (14, 15) | "Press Ctrl-S to save." twice | `Ctrl+S`, `Ctrl+S` | other | The first Ctrl+S opens Save's review and the second saves, and the note "Save first shows what saving changes." explains it. Should the spec name the review as a step of its own, such as "Review the changes."? **Settled** by every-screen.md [rule 2](every-screen.md#the-rules): the maintainer finds the review helpful, so it stays a step of its own, which Ctrl+S or Enter confirms. |
| 4 | use-a-look-that-no-terminal-uses (12) | "Press Ctrl-S to save." once | `Ctrl+S` | two ways | Keeping a used look opens Save's review, so one Ctrl+S saves here where other cases press two. Should Save take the same keys however the person reaches it? **Settled** by every-screen.md [rule 4](every-screen.md#the-rules): vtium-config has no Keep step, so Save opens only on Ctrl+S, File › Save… or the quit question, and takes the same keys from each. |
| 5 | let-programs-resize-the-console-s-grid (8) | "Press Enter for done." | `Enter` | leaves a place | Save's result stays open until Enter. Should it close on the next key the person presses, so they go on at once? |
| 6 | use-a-bigger-font-on-the-console (9, 10), set-up-a-private-kiosk-with-two-screens (12, 13), leave-after-using-a-look-without-saving (11, 12), save-on-quit-and-install-from-the-command-line (14, 15) | "Press q to quit." twice | `q`, `q` | comment explains | The first q asks a question whose bar reads `[s] Save, then quit  [Esc] Cancel  [q] Quit`. A note explains that the draft keeps the changes. Should the bar say what the second q does, such as `[q] Quit, the draft keeps them`? **Settled** by every-screen.md [rule 7](every-screen.md#the-rules): the question names each change, each choice says what it does, and `[q] Quit and discard` drops the changes. |
| 7 | make-a-look-on-the-command-line (1), check-what-activating-a-font-file-would-do (1), use-a-font-file-that-is-not-active (1), give-a-look-a-vtlook-on-the-command-line (1) | "Press q to quit." | `q` | leaves a place | The runner starts vtium-config before the first step, so a task done at the shell first quits it. Should a task that starts at the shell start there, with no vtium-config open? |
| 8 | let-programs-resize-the-console-s-grid, turn-on-use-with-allow-font-ops-off, show-a-terminal-on-a-display, show-a-terminal-on-a-display-that-reports-no-edid, show-two-displays-in-one-terminal, set-up-a-private-kiosk-with-two-screens | `terminal 100x40` or `terminal 100x50` in Given | none | name dodged | Each case grows the terminal past 100×30 so a line is on screen, and a comment says why: "the Flow tab lists the inputs below the displays". Should Set and Highlight scroll to a line below the screen's edge, as a person does? |
| 9 | change-the-font-set-of-a-look (4), create-a-new-look (8), label-a-display (6) | "Press Esc." to leave a card | `Escape` | cannot be told | The bar says `[Esc] Back, keep changes`, but the top row counts the change before Escape. Is a change kept as soon as it is made, so that the label should read `[Esc] Back`? |
| 10 | every case on the Flow tab, and each card | none | none | misreads as a field | The field read takes a heading and the text after it as a field: `CONFIGURATION`, `NEW ROUTE`, `DISPLAY PART`, `CHOOSE WHICH DISPLAYS THIS PART MATCHES` and `ADD A DISPLAY`. It also takes a card's title line, such as `big` with "No display shows this look". Should the spec say which lines of a screen are fields, so a heading or a title never reads as one? |
| 11 | every case that quits | none | `Ctrl+C`, or a signal | other | Today Ctrl+C and the signals quit without asking, because the draft keeps every change. Under every-screen.md [rule 7](every-screen.md#the-rules), a quit drops the changes that are not saved, and Ctrl+C at the question closes it as Esc does. Should Ctrl+C elsewhere ask the quit question, as q does? A signal cannot ask: should the draft then keep the changes for the next start, against rule 1, or drop them? |
| 12 | none | none | none | other | Under every-screen.md [rule 4](every-screen.md#the-rules) and [rule 7](every-screen.md#the-rules), a confirmed Use stays for that session only. When does that session end? It may end with the console's login session, as a font that `use-frit` switches does today (ADR-1201 D11). It may also end when vtium restarts or reloads its configuration, as a trial's configuration would. A reload, by Save or by `vtium reload`, reads the installed file and drops a confirmed Use that is not saved. |
| 13 | none | none | none | other | vtium takes `trial` and `preview` from root alone (ADR-1401 D12), and only `sudo vtium-config apply` stages what they try. So Use through vtium's banner (rule 4) asks sudo for the password at each Use, where `u` asks none today. Should vtium take Use's request from the user it serves, as it takes `reload`, or should each Use go through sudo? |
| 14 | none | none | none | no case | Under every-screen.md [rule 5](every-screen.md#the-rules), Use on the command line shows the same banner. No command uses a look today, and `vtium-config use-frit` switches a font with no banner. Which command is Use, and does `use-frit` become it or go? |

## Looks

| # | Case | Step | Keys | Kind | Question |
|---|---|---|---|---|---|
| 1 | create-a-new-look, make-a-look-and-use-it-on-the-console and five more | "2. Choose New." then "3. Erase the name." | `Choose "New"`, then `Erase` | other | New fills the name line with `new-look`, so the person erases it before typing. Should New open with an empty name line? **Settled** by every-screen.md [rule 8](every-screen.md#the-rules): New fills a default name, and typing replaces it whole. |
| 2 | the same seven cases | "2. Choose New." | `Choose "New"` | state left behind | The top row counts `● 1 not saved` before the look has a name, while the name line offers `[Esc] Cancel`. Should a new look reach the draft only once its name is kept? **Settled** by every-screen.md [rule 8](every-screen.md#the-rules): the look has its default name from the moment New makes it, so it reaches the draft at once. |
| 3 | choose-the-pointer-theme-of-each-look | "4. Press Esc." then "5. Choose small." | `Escape`, `Choose "small"` | leaves a place | The case leaves big's card to open small's. Should a look's card let the person move to another look without going back to the list? |
| 4 | check-a-look-s-font-set | "3. Set Font set to mono." and "4. Press Esc." | `Choose "mono" For "Font set"`, `Escape` | cannot be told | The case checks a look's font set by setting it again and seeing nothing change. The list's preview shows `Font set  mono` after step 1, and the card shows it after step 2. Should the task be to read the preview, with no Set? |
| 5 | try-a-size-of-a-look-on-the-console | "3. Highlight Size." to "7. Press Enter." | `Click "Size"`, `Enter`, `Down`, `Down`, `Enter` | other | Five steps of keys pick a size that other cases pick with "Set Size to 24 pt.". The case moves the highlight to read each size's cell line. Should the size list show each size's cell beside it, so one step picks a size? |
| 6 | let-programs-resize-the-console-s-grid | "11. Set Size to 24 pt." to "13. Press q to quit." | `Choose "24 pt" For "Size"`, `Escape`, `q` | state left behind | The case sets plain's size only to read its cell, then quits with "1 change is not saved" and leaves the quit question open as vtium restarts. Should the task end with nothing left open and no change left in the draft? |
| 7 | let-programs-resize-the-console-s-grid | "5. Press Ctrl-S to save." | `Ctrl+S` | cannot be told | Save's review says "Console will not restart." A note, not the screen, says allow-window-ops waits for vtium to start again. Should Save's review say when a setting takes effect? |
| 8 | let-programs-resize-the-console-s-grid | "14. Restart vtium." | restart | other | The case ends at the restart, and no step shows a program resizing the grid. Should the task end once a program has resized the grid? |
| 9 | make-a-font-set-from-a-font-for-each-role | "2. Highlight mono." then "3. Press n." | `Click "mono"`, `n` | comment explains | The note says "On a font set, n opens the form for a new font set." The list's bar reads `[n] New` on a look and on a font set alike. Should the list offer a new font set by a name of its own, such as "Choose New font set."? |
| 10 | make-a-font-set-from-a-font-for-each-role | "6. Choose Name." | `Choose "Name"` | misreads as a field | Before a name is typed, the Name line shows "made from the text font", and the field read takes that hint as the name. Should the form show an empty name with the hint beside it? **Settled** by every-screen.md [rule 8](every-screen.md#the-rules): the form fills a default name, so the Name line shows a name and not a hint. |
| 11 | check-which-terminal-uses-a-look, create-a-new-look and every case on the list | "Go to the Looks tab." | `Click "Looks"` | misreads as a field | The list's line `default · built in` reads as the field `default` with the value "· built in". A font set's preview, `Font set mono  used by big`, reads as the field `Font set mono`. Should the list and its preview set each label apart from its value? |
| 12 | use-a-bigger-font-on-the-console | Given: `look = big` in vtium.conf | none | name dodged | vtium.conf names a look that does not exist yet, so the new look reaches the console with no step in the Flow tab. Should the task give the look to the console as a step? |
| 13 | use-a-look-that-no-terminal-uses (10, 11) and make-a-look-and-use-it-on-the-console (10 to 13) | "Press u." then "Press Enter to keep.", or "Set Look to big." in the Flow tab | `u`, `Enter`; or `Click "Flow"`, `Choose "console"`, `Choose "big" For "Look"`, `Escape` | two ways | Two cases give a new look to the console in different ways. Which way should the spec's task take, or should it keep both? **Settled** by every-screen.md [rule 4](every-screen.md#the-rules) and [rule 6](every-screen.md#the-rules): the spec keeps both, as two actions. Use applies the look, and once confirmed gives it to the console's display group. Set Look on the Flow tab changes the configuration and applies nothing. |
| 14 | make-a-look-on-the-command-line and create-a-new-look | the command `vtium-config look add big`, or the steps on the Looks tab | commands, or macro lines | two ways | A look is made at the shell or in the TUI. Should the spec keep both tasks? |
| 15 | none | | | no case | The list offers `[r] Remove`. Should the spec have a task that removes a look? |
| 16 | none | | | no case | The list offers `[c] Copy`. Should the spec have a task that copies a look? |
| 17 | none | | | no case | Should the spec have a task that renames a look? |
| 18 | none | | | no case | A font set offers `[e] Edit`. Should the spec have a task that changes a font set's fonts? |
| 19 | none | | | no case | Should the spec have a task that chooses or makes a color scheme? |
| 20 | none | | | no case | Every card offers `[Ctrl+Z] Undo` once a change is made. Should the spec have a task that undoes a change? |

## Fonts

| # | Case | Step | Keys | Kind | Question |
|---|---|---|---|---|---|
| 1 | check-if-the-built-in-font-can-be-turned-off | Given: `font-name = mono` | none | name dodged | When the console draws the built-in font, the Fonts tab names vtium-builtin on two lines, so the case gives the console another font. Should the Fonts tab name each font once? |
| 2 | check-if-the-built-in-font-can-be-turned-off, through the macro refuse-builtin | "1. Play the macro refuse-builtin." | `Alt+N`, `Type "?"`, `Type "vtium-builtin"`, `Enter`, `Click "vtium-builtin"`, `Space` | state left behind | The search's filter `? vtium-builtin` stays open over the Fonts tab after Space, so the macro rests at `any.filter`. Should the filter close once the person acts on a font it found? |
| 3 | the macro refuse-builtin | its comment | none | comment explains | The comment says vtium-builtin "is below the screen, and a Click reaches only what the screen shows, so the search finds it first". This is every screen 8 seen from the Fonts tab. Should a step reach a font below the screen's edge without a search? |
| 4 | check-if-the-built-in-font-can-be-turned-off | the expected result after step 1 | `Space` | cannot be told | Space says "This font is always active. vtium has the font built in." The facts pane already shows `● always active`, so `check screen shows "always active"` holds before Space too. Should Space say something the screen did not show, such as "The built-in font cannot be turned off."? |
| 5 | check-if-the-built-in-font-can-be-turned-off | the Space of the macro | `Space` | other | On vtium-builtin's line the bar reads `[Ctrl+F] Search  [Esc] Clear  [F1] Help`, with no Space. Should the bar show Space on the built-in font, with a label that says what it does there? |
| 6 | activate-a-font-file-and-install-it | "2. Choose BDF and PCF fonts." | `Choose "BDF and PCF fonts"` | passed through | The case opens the font's class only to reach wide. Should a person highlight a font by its name from the Fonts tab? |
| 7 | turn-on-use-with-allow-font-ops-off | "12. Restart vtium." and its note | restart | comment explains | vtium-config asks the console about allow-font-ops once, when it starts. The note "Start vtium-config again, and u uses a look on the console." ends the task before Use. Should vtium-config ask the console again after a save or a restart, so Use works at once? |
| 8 | turn-on-use-with-allow-font-ops-off | "3. Press u." | `u` | other | Use says "Use is off: allow-font-ops is off. Turn it on in Settings › Fonts and text." The person then takes four steps through the Settings tab to turn it on. Should Use offer to turn allow-font-ops on from where it refuses? |
| 9 | activate-a-font-file-and-install-it and use-a-font-file-that-is-not-active | Space in the Fonts tab, or `vtium-config activate` | `Space`, or a command | two ways | A font file is activated in the TUI or at the shell. Should the spec keep both tasks? |
| 10 | activate-a-font-file-and-install-it | "1. Go to the Fonts tab." | `Click "Fonts"` | misreads as a field | The filter line `Show: All fonts ▾` reads as a field with the value "3 fonts · 2 active". Values cut short, such as `active · top level · 1 fi…`, read as the whole value. Should the Fonts tab's lines fit their values, or end where the field read can tell? |
| 11 | none | | | no case | The bar offers `[Space] Deactivate` on an active font. Should the spec have a task that deactivates a font? |
| 12 | none | | | no case | The Fonts tab offers `[p] Preview`. Should the spec have a task that previews a font? |
| 13 | none | | | no case | Only the macro refuse-builtin searches. Should the spec have a task that finds a font by its name? |
| 14 | none | | | no case | Should the spec have a task that installs a font file the machine does not have yet? |

## Effects

| # | Case | Step | Keys | Kind | Question |
|---|---|---|---|---|---|
| 1 | give-a-look-a-vtlook | "3. Set vtlook to amber." | `Choose "amber" For "vtlook"` | other | The task's title says "effect", and the card's line says `vtlook`. Should the card's line say "Effect", the word the task uses? |
| 2 | check-which-effect-a-terminal-shows | "2. Choose console." | `Choose "console"` | misreads as a field | The card's line `Font set from vtium.conf  →  look warm  →  Virtual-1` reads as the fields `Font set from vtium.conf` and `look warm`, each with the value "→". Should the chain be drawn so that it reads as one line? |
| 3 | give-a-look-a-vtlook and give-a-look-a-vtlook-on-the-command-line | the steps on the Looks tab, or `vtium-config look set plain --vtlook amber` | macro lines, or a command | two ways | An effect is set in the TUI or at the shell. Should the spec keep both tasks? |
| 4 | none | | | no case | No case opens the Effects tab, though the terminal's card says "The Effects tab shows its filters." Should the spec have a task that shows an effect's filters? |
| 5 | none | | | no case | Should the spec have a task that takes the effect off a look? |
| 6 | none | | | no case | Should the spec have a task that tries an effect on the console with Use before it is saved? |
| 7 | none | | | no case | Should the spec have a task that makes or changes a vtlook? |

## Displays and keyboards

| # | Case | Step | Keys | Kind | Question |
|---|---|---|---|---|---|
| 1 | show-a-terminal-on-a-display-that-reports-no-edid | "4. Press Left." and "5. Press Left." | `Left`, `Left` | name dodged | "Display" names both NEW ROUTE's box and the PARTS template, so the case moves by keys. A note explains: "The highlight is on the Display template". Should the template have a name of its own, so the step reads "Choose Add display."? |
| 2 | show-a-terminal-on-a-display-that-reports-no-edid | "6. Press Enter." to "8. Press Enter." | `Enter`, `Click "All displays"`, `Enter` | passed through | Space on DVI-I-1 says "Pick All displays in its place.", but the case first adds All displays to PARTS through the template's screen `ADD A DISPLAY`. Should vtium-config offer All displays where it refuses the display? |
| 3 | set-up-a-private-kiosk-with-two-screens | "12. Press q to quit." to "14. Run `vtium-config set policy closed`." | `q`, `q`, a command | other | The Flow tab shows "policy open" on its CONFIGURATION line, yet the case leaves vtium-config to close the policy. Should the Flow tab let the person set the policy? **Settled** by heads-and-rules.md [Flow tab rule 1](heads-and-rules.md#rules-on-the-flow-tab): the person sets the policy on the Flow tab. |
| 4 | the four cases that add a route | "Highlight HDMI-A-1." then "Press Space to pick." | `Click "HDMI-A-1"`, `Space` | other | Each part of a route takes two steps, 12 Space presses in all. Should one step pick a part, such as "Pick HDMI-A-1."? |
| 5 | label-a-display | "2. Choose HDMI-A-1." | `Choose "HDMI-A-1"` | misreads as a field | The part's card shows `Label  none, [Enter] adds one`, and the field read takes the hint as the label. Should an empty label show as empty, with the hint on the bar? |
| 6 | none | | | no case | `a` names the new display group display-group-1, and no step names it. Should adding a route ask for the display group's name? **Settled** by every-screen.md [rule 8](every-screen.md#the-rules): the display group keeps its default name, and the person can rename it. |
| 7 | none | | | no case | A display group's card offers `[e] Revise this route`. Should the spec have a task that changes a route's parts? |
| 8 | none | | | no case | Should the spec have a task that removes a route? |
| 9 | none | | | no case | A display group's card says `Name  console  [Enter] types a new name`. Should the spec have a task that renames a display group? |
| 10 | none | | | no case | NEW ROUTE offers "[p] for a 10 s live trial first". Should the spec have a task that tries a route before adding it? **Partly settled** by every-screen.md [rule 4](every-screen.md#the-rules): the live trial of a route is Use, so a confirmed route stays in the running session. Whether the spec has the task is still open. |
| 11 | none | | | no case | The intro of label-a-display names labels for input devices too. Should the spec have a task that labels a keyboard? |

## Installing and putting back

| # | Case | Step | Keys | Kind | Question |
|---|---|---|---|---|---|
| 1 | check-for-an-earlier-vtium-conf and put-back-the-vtium-conf-from-before-an-install | "Press Alt-F." then "Choose History." | `Alt+F`, `Choose "History"` | passed through | Both cases open File's menu to reach History. Should the spec reach History in one step? |
| 2 | check-for-an-earlier-vtium-conf | "5. Press Esc." | `Escape` | state left behind | Escape closes History's list, and File's menu stays open where the case ends. Should Escape on History close the menu with it? |
| 3 | put-back-the-vtium-conf-from-before-an-install | "6. Press Enter." | `Enter` | name dodged | Each snapshot is named by the time of its install, which differs on each run, so the case presses Enter on the first one. Should History mark the newest snapshot in words a step can name, such as "Choose the newest snapshot."? |
| 4 | leave-after-using-a-look-without-saving | "9. Press Enter to keep." then "10. Press Esc." | `Enter`, `Escape` | other | Enter on "Keep this look?" opens Save's review, and Escape there puts the console back. Two notes explain it. Should Keep keep the look on the console until the person saves or quits, or should its label say that it opens Save? **Settled** by every-screen.md [rule 4](every-screen.md#the-rules): vtium-config has no Keep step. k in vtium's banner confirms the look, which becomes a change that is not saved, and Save is a step of its own. |
| 5 | use-a-bigger-font-on-the-console and save-on-quit-and-install-from-the-command-line, beside make-a-look-and-use-it-on-the-console | quit, then `vtium-config install`; or Save in the TUI | commands, or `Ctrl+S` twice | two ways | The draft is installed at the shell or saved in the TUI. Should the spec keep both tasks? **Settled** by every-screen.md [rule 7](every-screen.md#the-rules): no quit leaves a change in the draft, so a change made in the TUI is saved in the TUI, on Ctrl+S or on the way out. `vtium-config install` stays for changes made with commands. |
| 6 | none | | | no case | File's menu offers "Revert to saved…". Should the spec have a task that drops the changes not saved? |
| 7 | none | | | no case | A snapshot offers `[v] View changes`. Should the spec have a task that shows what a snapshot would change? |
| 8 | none | | | no case | After a restore, vtium-config says "Press [Ctrl+Z] to undo." Should the spec have a task that undoes a restore? |
| 9 | none | | | no case | A trial that no key answers goes back and installs nothing. Should the spec have a task where the person lets the trial run out? |
| 10 | none | | | no case | The quit question offers `[s] Save, then quit`. Should the spec have a task that saves on the way out? **Settled** by every-screen.md [rule 7](every-screen.md#the-rules): `[s] Save now`, the task "How do I save my changes when I quit?" in [Installing and putting back](install-and-restore.md). |
| 11 | use-a-look-that-no-terminal-uses | "13. Press k on the console to keep the new configuration." | `k` on the console | other | Under every-screen.md [rule 4](every-screen.md#the-rules), k in vtium's banner confirms a used look. Save's install then runs vtium's own live trial, where k keeps the new configuration a second time (ADR-1401 D12). Should Save skip that trial when the running session already runs the configuration it installs? |

## Questions still open

These questions wait for the maintainer, by family and number. A partly settled question counts as open.

| Family | Open | Settled | Questions still open |
|---|---|---|---|
| Rules on every screen | 10 | 4 | 2 (u and the tabs), 5, 7 to 14 |
| Looks | 16 | 4 | 3 to 9, 11, 12, 14 to 20 |
| Fonts | 14 | 0 | 1 to 14 |
| Effects | 7 | 0 | 1 to 7 |
| Displays and keyboards | 9 | 2 | 1, 2, 4, 5, 7 to 9, 10 (whether the task exists), 11 |
| Installing and putting back | 8 | 3 | 1 to 3, 6 to 9, 11 |

Every screen 12 to 14 and installing and putting back 11 ask what the Use rules leave open. They ask how long a confirmed Use lasts, whether each Use needs sudo, which command is Use, and whether Save repeats vtium's live trial.

Some open questions now lean on a rule. Looks 6 can end its task with `[q] Quit and discard` (every-screen.md rule 7). Fonts 8 offers to turn allow-font-ops on where Use refuses, but Use no longer passes through OSC 50 (rule 4), so allow-font-ops may no longer stop it. Fonts 7 ends its task by starting vtium-config again, which the Flow tab's rule against quitting and coming back may answer on the Fonts tab too. Installing and putting back 6 asks for Revert to saved, which Quit and discard now does on the way out. Installing and putting back 9 lets a trial run out, as Use's countdown now does in vtium's banner.

## References

- [ADR-1519](../../../architecture/project/ADR-1519-vtium-config-s-interface-work-is-acceptance-test-driven-a-ui-spec-states-each-task-in-a-person-s-words-an-acceptance-test-case-encodes-it-and-fails-first-and-a-card-makes-it-pass.md) D4: the review and its seven kinds of detour.
- [The use-case reader](https://github.com/vtium/vtium/blob/main/tools/use-cases/README.md#the-plan): the plan and the records of `plan.tsv`.
