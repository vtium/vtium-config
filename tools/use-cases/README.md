# The use-case reader

vtium-config's use cases are how-tos in the person's words, such as "How do I create a new look?". Each one is an acceptance test case: a `.case` file under `crates/vtium-config/tests/acceptance/`, in a folder for each type of task. A case is test material only, and no package carries one. This tool, the package vtium-use-cases, reads every case and turns each one into a plan. Two runners play the same plans: the stand-in runner of vtium-config's scenario tests, and tier 3's runner against a real vtium console in a VM. So a case means the same steps in each. The tool also judges the checks that read files, so both runners judge a file the same way.

The scenario tests use the tool as a library. Tier 3 runs it as the program `use-cases`, which writes the plans onto the run's disc and judges the files the guest copies out. The guest runs no Rust of the tests.

## Play one task in both runners

For example, [hide an active family and keep its font in a look](../../crates/vtium-config/tests/acceptance/looks/keep-a-hidden-font-active.case). Run the case locally while editing its steps.

```sh
VTIUM_USE_CASE=looks/keep-a-hidden-font-active cargo test -p vtium-config --test scenarios every_use_case -- --nocapture
```

To play the same steps on VT 5 in the [tier 3 guest](../tier3/README.md#use-cases), run

```sh
T3_USE_CASE=looks/keep-a-hidden-font-active make tier3 VARIANTS=use-cases FEATURES=images
```

The guest drives the TUI through its macro player. It can also press a key on the console to keep a trial, save files under `/etc/vtium` in the guest and restart vtium. `FEATURES=images` lets the console draw the previews. To see the guide's example, record the steps of making and using a look with `make demo-video CASE=looks/make-a-look-and-use-it-on-the-console`.

Both runners match a prefix. Use `looks/keep-` to check visibility, drawing choices and display density together. Omit the prefix variable to play every case. The VM report at `target/tier3/report.json` distinguishes cases the prefix left out from cases the guest could not run.

## How a case reads

A case is a text file of lines. A line that starts with `#` is a comment for whoever writes the case, and a blank line says nothing. A line indented by four spaces belongs to the `file`, `frit` or `draft` line above it, or to the step `Edit vtium.conf in another editor.` or `Press e to edit as text.` above it. A tab anywhere fails the case, because the plan separates its fields with tabs.

A case reads in three parts, in the structure of Gherkin's Given, When and Then, though the file is not Gherkin. Each part begins with a line that holds only its heading:

- The case's head comes first, before any heading: its `kind`, `title`, `intro`, `see` and `waits-for` lines.
- `Given`, the preconditions, comes once: the lines that set up the machine before the first step.
- `When`, the steps, holds one numbered step or more, in the person's words, with their `note` lines.
- `Then`, the expected results, follows a `When` and holds the checks after its last step, with their `at` and `look-for` lines. A `Then` may also follow `Given` directly, for the checks at the start, before the first step.

A case goes on with `When` and `Then` as often as it checks something between its steps. The numbers of the steps run on from one `When` to the next. A line in another part than its own fails the case with its line. For example:

```
kind how-do-i
title How do I make a look?

Given
file etc/vtium.conf
    version = 1

Then
at the start
check console draws vtium-builtin

When
1. Go to the Looks tab.
2. Choose New.
Then
check screen shows "New look"

When
3. Press q to quit.
Then
check exited 0
```

| Line | What it says |
|---|---|
| `Given`, `When`, `Then` | The heading of a part, alone on its line. |
| `kind KIND` | `how-do-i`, `i-want-to` or `check-if`. The title then begins "How do I", "I want to" or "Check if". |
| `title TEXT` | The task in the person's words. |
| `intro TEXT` | A paragraph of the help page, before the steps. A case can have several. |
| `see TARGET` | A related page: another case by its name, such as `looks/create-a-new-look`, or a page of the repository by its path, ending in `.md`. The target must exist. |
| `waits-for TEXT` | The defect that makes the case fail today. Both runners report the case as expected to fail until the defect is fixed. |
| `terminal COLSxROWS` | The terminal's size, 100×30 unless a case says otherwise. |
| `head NAME` | The head the console runs, `console` unless a case says otherwise. |
| `session away` | vtium-config runs away from the console, in a terminal that is no console of vtium, as over ssh. No key of the person's reaches vtium's banner, so Save installs with no trial. vtium-config runs on the console, `session console`, unless a case says otherwise. |
| `file PATH` | A file of the machine at PATH under its root, such as `etc/vtium.conf`, with the indented lines below as its text. |
| `frit NAME` | The font set NAME, the file `etc/fonts/NAME.vtfrit`, with the indented lines below as its text. |
| `font PATH WxH` | A bitmap font at PATH whose character cell is W×H pixels, 1 to 64 wide and 3 to 255 high. The plan writes it in BDF. |
| `device display CONNECTOR [MAKER:PRODUCT:SERIAL] [on a card with no path]` | A connected display, with its monitor's EDID if it reports one. It sits on the card at `pci-0000:00:01.0`, the PCI address of tier 3's guest's card, so a rule such as `display connector:pci-0000:00:01.0/HDMI-A-1 -> console` names it in both runners. With `on a card with no path`, it sits on a card under no bus, such as a virtual card, so that without a udev daemon only its EDID tells it apart. |
| `device keyboard VENDOR:PRODUCT [path:PATH] [serial:VENDOR:PRODUCT:SERIAL] NAME`, the same for `device mouse` | A connected input device, by its id in hex and its name. Before the name, `path:` gives udev's `ID_PATH` of the device, and `serial:` its USB serial as vtium reads it from udev's `ID_VENDOR_ID`, `ID_MODEL_ID` and `ID_SERIAL_SHORT`. vtium-config names a device by its serial, or by its path where another device shares its id, so a rule that names either places the device only when its line gives that key. Without `path:`, the stand-in machine puts the device on a USB port of its own. |
| `draft from-installed` | The draft starts as a copy of the installed vtium.conf, as it does without a `draft` line. A `draft` line alone starts the draft with the indented text below it instead. |
| `N. SENTENCE` | Step N, numbered from 1 without a gap, in the person's words. It goes under `When`. |
| `note TEXT` | A paragraph of the help page after the step above it, under the same `When`. |
| `look-for TEXT` | What a person should see after the step above it, under `Then`. The maintainer judges it from a picture, and neither runner passes or fails it. |
| `at NAME` | The name of the point that the checks below it belong to, until the next step. It goes under `Then`. |
| `check ...` | A check of what holds after the step above it, or at the start before the first step. It goes under `Then`. |

A path under the root neither starts at `/` nor climbs out with `..`. In the text of a file, a command and a check, `ROOT` stands for the machine's root. `ROOT/etc` is vtium's folder of configuration, `/etc/vtium` on a real machine. The rest of `ROOT` is a folder that root owns, for the font files and any other file.

### The steps

A step is a sentence that ends with a period. A label, a value or a text may stand in double quotes, so that it can end with a period of its own. The plan turns each sentence into the lines of a macro that do what a person does, or into a command or a restart:

| Sentence | In the plan |
|---|---|
| `Go to the Looks tab.`, `Start on the Looks tab.` | `Click "Looks"` |
| `Choose New.` | `Choose "New"` |
| `Highlight mono.` | `Click "mono"` |
| `Pick HDMI-A-1.` | `Click "HDMI-A-1"`, then `Click Mouse "HDMI-A-1"` |
| `Set Font set to mono.` | `Choose "mono" For "Font set"` |
| `Erase the name.`, `Erase the text.` | `Erase` |
| `Type big.` | `Type "big"` |
| `Press Ctrl-S to save.` | a check that the screen offers `[Ctrl+S] Save`, then `Ctrl+S` |
| `Press s to save, then quit.` | a check that the screen offers `[s] Save, then quit`, then `s` |
| `Press u.` | `u` |
| `Press k on the console to keep the new configuration.` | a wait until the console shows the trial of the new configuration, then `k` on the console's keyboard |
| `Press Esc.` | `Escape` |
| `Wait 5 seconds.` | `Sleep 5s` |
| ``Run `vtium-config install`.`` | the command, which the session's shell runs as the person |
| `Restart vtium.` | a restart of vtium, which then reads the installed files again |
| `Log out of the console and log in again.` | the session on the console ends and a new login starts there; where a Save away from the console told vtium that the installed files wait for the next session, vtium reads them first |
| `A program asks for a grid of 100x40.` | a program's request for a grid of that many columns and rows, XTWINOPS 8 (`CSI 8 ; 40 ; 100 t`), written on the console's terminal |
| `Edit vtium.conf in another editor.` | the installed vtium.conf saved with the text of the indented lines below the step, as root saves it, while vtium-config holds what it shows |
| `Press e to edit as text.` | a check that the screen offers `[e] Edit as text`, then the text of the indented lines below the step for the person's editor, then `e`, which runs the editor; the editor saves the file it is given with that text and exits |
| `Play the macro refuse-builtin.` | the macro's own lines, each step of it that acts, in order |

`Play the macro NAME.` plays `crates/vtium-config/tests/scenarios/macros/NAME.vtmacro`. The name uses lowercase letters, digits, and hyphens. A missing macro fails the case at the line of the step. The plan includes the macro's steps so that the tier 3 guest needs only the plan. The runner plays live from its first line, so the plan leaves out the macro's own `Set Live`. The player waits at each `Expect At`, and the case checks the outcome.

A key is named as a person reads it: a letter, `Esc`, `Enter`, `Space`, `PgUp`, `PgDn`, or a chord such as `Ctrl-C`. The macro format's own parser reads each key and label, so a step that a macro cannot play fails the plan with the case's line. A `Press` step with a label first checks that the screen offers the key with that label. The action bar shows a key in brackets and its label with a capital, as in `[Ctrl+S] Save`, so the plan writes the label that way. The runner judges the check, not the macro: it reads the latest screen the player wrote, and presses the key only when that screen's words, read with one space between each, hold the key and its label. Otherwise the step fails, naming the key and the label. A macro line in a plan acts, and the plan writes no `Expect` step for a sentence of the case. A key the bar keeps behind `[.] More` is pressed with no label, as `Press u.`. A key `on the console` is pressed on the console's keyboard, which vtium reads itself, and the words after `to` say what it does for the person. It answers the trial of the new configuration that a Save or an Install started in the step before (ADR-1401 D12): that step goes on until the key ends the trial, so it has no checks of its own, and a case writes them after the key. A case keeps each Save and Install this way, as a person does, and a trial that no step answers goes back and installs nothing. `Choose`, `Choose … For` and `Erase` are the three macro steps that the player resolves from the TUI's state, and the plan writes them through the macro format's own step type. `Choose` presses a button or a menu item, or opens the line that begins with its label. A list of choices marked ● and ○ is reached through `Set FIELD to VALUE.`, since the marks begin its lines. `Pick` reaches a box as `Highlight` does, and then clicks it with the mouse, the one click that picks a display or an input device on the Flow tab.

### Where a case starts

A task done at the shell starts at the shell. A case whose first step runs a command, restarts vtium, logs out of the console, has a program ask for a grid or edits vtium.conf in another editor starts with no vtium-config open, just as a person types the command at the shell's prompt. A case whose first step is in the TUI, such as a `Go to`, a `Press` or a `Choose` step, starts with vtium-config open on its first screen. The runner opens vtium-config after the checks at the start and before the first step, so the first step's label check reads the screen vtium-config opened on. The plan records where the case starts, and both runners read that record, so neither runner decides it for itself. A later step in the TUI opens vtium-config again where it does not run, as a person starts it again after a command. A command comes only once vtium-config has left, so a case quits vtium-config before a step at the shell. A program's request for a grid and an edit in another editor need no quit: each happens beside vtium-config, which goes on running with what it shows.

### The checks

| Check | What must hold |
|---|---|
| `check screen shows "TEXT"`, `check screen lacks "TEXT"` | The screen vtium-config drew shows the text, read with one space between words, or does not. |
| `check said shows "TEXT"`, `check said lacks "TEXT"` | What the case's commands printed holds the text, or does not. |
| `check draft has "TEXT"`, `check installed lacks "TEXT"` | The draft, or the installed vtium.conf, holds the text, or does not. `batch` in place of `draft` reads the installed batch.conf. |
| `check draft head NAME KEY VALUE` | vtium takes VALUE for KEY on the head NAME when it runs the file: from the head's section, else its look's, else the top level. The key `look` reads the head's own section. `installed` in place of `draft` reads the installed vtium.conf. |
| `check draft look NAME KEY VALUE` | The section `[look NAME]` sets KEY to VALUE. |
| `check draft display NAME reaches PLACE`, `check draft input NAME reaches PLACE` | Under the file's rules, vtium puts the device on the head PLACE, or with `roams`, `ignored` or `off`, it does that with the device. |
| `check console font NAME` | The console was last asked for the font set NAME. |
| `check console draws NAME` | The console draws the font set NAME. |
| `check console fell-back yes`, `check console fell-back no` | The console draws the built-in font in place of the set it was asked for, or it does not. |
| `check console cell WxH`, `check console grid COLSxROWS` | The console's character cell in pixels, and its grid. |
| `check console palette NAME` | The console's sixteen colors are those of the palette NAME, or `custom`. |
| `check console runs NAME` | The configuration the console runs declares the display group NAME, as after the live trial of a route that `k` kept. The stand-in runner reads the vtium.conf its console last ran, and tier 3's runner the display groups vtium has logged a line for since it started. |
| `check console received "TEXT"`, `check console never-received "TEXT"` | The bytes vtium-config sent the console hold the text, or do not, with `\e` read as ESC. Only the stand-in runner can read them. |
| `check field "LABEL" shows "VALUE"` | The line labelled LABEL shows VALUE, as the player finds the field on the latest screen and writes it to the fields file beside the step file. The value must be VALUE whole. The player writes it without the marks the screen draws beside it, such as the `◂ ▸` of a highlighted line, or the `_` drawn for the cursor after a text being typed. A line being typed shows only the text typed, and `""` before any is. A label the screen lacks fails, naming the label and the labels the screen has. |
| `check changes wait to be saved`, `check no change waits to be saved` | The open document holds changes not saved, or holds none, as the top row's count of them says. The count lies outside the viewer, so a field check cannot read it. The runner reads the latest screen's first row, whose right end shows the document's facts in the first form that fits the row. The mode of the run, `LIVE`, comes first. When changes wait, the count follows: `● 3 not saved`, or `3 not saved` without ●, or `● 3` with ● in place of its words, or `●` alone where the count cannot be opened. Any problems come last, `2 problems` or the number alone. Where even the numbers do not fit, the mode goes. A row whose end is in no such form fails either check, so a count that moves fails rather than reads as none. `tests/top-rows` holds each form as vtium-config's frame draws it, and the tests of both runners read those rows. |
| `check command exited STATUS` | The last command the case ran exited with STATUS. |
| `check the screen matches its baseline` | The whole screen after the step is the case's state baseline for that step, `baselines/CASE/step-N.txt` beside the cases, once what changes from run to run is masked. Only the stand-in runner judges it. Tier 3's runner skips it and says so in its log, because it maps the case's devices onto its guest's, so its screens differ. [The scenario tests' README](../../crates/vtium-config/tests/scenarios/README.md#the-acceptance-test-cases) describes the baselines, their masks and their review. |
| `check exited STATUS` | vtium-config exited with STATUS, or with `no`, it still runs. |
| `check nothing changed` | The draft, the files under vtium's folder and the console are as they were at the start. The plan of every "Check if" case ends with this check. |

A check's words may stand more than one space apart in a case, and the check means the same. The plan writes each check in its one form: its words one space apart, a quoted text as the case wrote it, and ESC as `\e`. Both runners read the plan's text, and tier 3's runner matches the whole text of some checks, so the one form makes a check mean the same in each. `tests/canonical-checks` lists each form of check in it.

The tool judges the checks of the files, the ones that read `draft`, `installed` or `batch`, and the files' part of `nothing changed`. Each runner reads the rest from its console, its screen and its commands. The stand-in runner judges a field and the top row's count through the tool's `judge_screen`, and tier 3's runner reads them the same way. The stand-in runner judges a screen against its baseline through the tool's `baselines` module, which masks the screen, keeps the baselines and their list of those not yet approved, and finds a baseline that no check names.

## The plan

`Plan::of` turns a case into its plan on a machine whose root lies where a `Root` says. The plan holds the machine's files at their full paths, the fonts written in BDF, the draft, the devices, and where the case starts. It holds the checks at the start and each step in order. A step holds its actions, the checks after it with the name of their point, and what a person should look for. A check after a step with no `at` line belongs to the point `after step N`.

`Plan::write` writes a plan into a folder of its own:

- `plan.tsv`, one record a line, with its fields separated by tabs;
- `machine/`, each of the machine's files at its full path under this folder, so `machine/etc/vtium/vtium.conf` is `/etc/vtium/vtium.conf`;
- `draft`, the draft's text, when the case gives one;
- `edits/N`, the new text of the file that step N edits in another editor, or the text the person leaves in the editor that step N runs.

The records of `plan.tsv` come in this order:

| Record | Fields |
|---|---|
| `plan` | the version of the plan's format, `1` |
| `case`, `kind`, `title` | the case's name, its kind and its title |
| `waits-for` | the defect the case waits for, when it waits for one |
| `terminal`, `head` | the terminal's size as `COLSxROWS`, and the head |
| `session` | `away`, where vtium-config runs away from the console; the plan writes no `session` record for a case that runs on the console |
| `starts` | where the case starts: `tui` when its first step is in the TUI, so vtium-config opens before it, or `shell` |
| `file` | a file of the machine, by its full path |
| `device` | a device, in the words of the case's `device` line |
| `draft` | `from-installed`, or `draft` for the text in the file `draft` |
| `check` | the step it follows, 0 for the start; the case's line, 0 for a check the plan adds; the point's name; the check's words in their one form |
| `step` | the step's number, the case's line and the sentence |
| `offered` | the step's number, the key and the label that the screen must offer before the key is pressed, as the action bar shows them, such as `Ctrl+S` and `Save` |
| `macro`, `command`, `restart`, `login` | the step's number, and the macro line or the command |
| `grid` | the step's number, and the grid a program asks for as `COLSxROWS` |
| `edit` | the step's number, and the full path of the file another editor saves, whose new text is the file `edits/N` beside `plan.tsv` |
| `editor` | the step's number: the person's editor, which the step's key runs next, saves the file it is given with the text of the file `edits/N` beside `plan.tsv` |
| `trial`, `console` | the step's number, and for `console` the key pressed on the console, as the case names it |
| `look-for` | the step's number, and what a person should see |

Each step's `step` record comes first, then its actions, its checks and its points to look for.

## The program

```sh
cargo run -p vtium-use-cases -- plan [--out DIR] [--etc PATH] [--root PATH] [--guest FILE] [CASE...]
```

`use-cases plan` writes the plan of every case, or of each case it names, into `DIR/FOLDER/NAME/`. DIR is `target/use-cases` by default. By default, `ROOT/etc` names `/etc/vtium` and the rest of `ROOT` names `/usr/local/share/fonts/vtium-use-cases`, the folders of tier 3's guest. That folder lies under `/usr/local/share/fonts`, one of the system's font folders. The guest's root owns it on a filesystem that stays mounted, as vtium requires of a font it activates.

```sh
cargo run -p vtium-use-cases -- judge --case CASE --step N --files DIR [--start DIR] [--devices FILE] [--guest FILE]
```

`use-cases judge` judges the checks of the files after step N, step 0 being the start. DIR holds a copy of `/etc/vtium` as `etc/` and the person's draft as `draft`. `--start` names a folder of the same kind as it was at the start, which `nothing changed` compares against. `--devices` names a file of the machine's devices, which replace the case's own. Each line is a case's `device` line without the word `device`. The program prints `ok` or `FAIL` for each check it judges, with what it found, and `runner` for each check that only a runner can read. It exits 1 when a check fails, and 2 when it cannot read the cases or the files.

`--guest FILE` names the devices of a machine that has others than the cases, such as tier 3's guest, in the form of `--devices`. Each device a case names maps onto the machine's device of the same kind, in order. So the case's first display maps onto the machine's first display, and its first keyboard onto the machine's first keyboard. A display on a card with no path is a kind of its own, and maps only onto such a display of the machine. The case then names the machine's connector, EDID, name and id wherever it named its own, in its `device` lines, its steps, its checks and its files. A name inside a longer word, such as `DP-1` in `eDP-1`, stays. Both commands read each case so mapped, so the plan clicks the machine's label and the judge places the machine's devices. When the machine has fewer devices of a kind than a case, the case cannot run there: the command names the case's device and exits 3, so a runner can tell that apart from a failure.

Both commands read the cases of the checkout the program was built in, and `--repo DIR` names another checkout.

## Tests

`cargo test -p vtium-use-cases` runs the tool's tests, and `make test-tools` runs them too. They read every case of vtium-config, check each line of the format, and check the plan and the judge on small cases of their own. The font helper's own reader reads each font a plan writes.

References:
- ADR-1516 D1 and D2: one set of cases, two runners, and the plan with its machine, steps, checks and points to look at.
- ADR-1516 D3: what each sentence of a case becomes, and the three macro steps the player resolves from the TUI's state.
- ADR-1516 D4: the checks, and the judge of the files that both runners use.
- ADR-1516 D8: the `look-for` line.
- ADR-1516, its second probe: the cases' devices map onto those of tier 3's guest.
- ADR-1516, its note of 2026-12-08: the console's display named by its connector, and a trial kept through a step of the case.
- ADR-1401 D12: the trial of a new configuration, which only a key at the machine keeps.
- The UI spec's Fonts and looks, decision 2 (`docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md`): away from the console, Save installs with no trial, so a case says `session away`.
- ADR-1205: a font is activated only from a root-owned folder on a filesystem that stays mounted.
- ADR-1518 D2: an acceptance test case in three parts, its folder of its own, and no package that carries one.
- ADR-1518 D3: the runner, not the macro, checks a `Press` step's label, and reads the screen vtium-config opened on before the first step; a step plays a macro by its name.
- The UI spec's gaps, every screen row 7 (`docs/design-notes/vtium-config/ui-spec/gaps.md`): a task done at the shell starts at the shell.
- ADR-1518 D2 and D4: a field read by its label from the fields file the player writes, the top row's count of the changes not saved, and a command's exit status.
- ADR-1518 D2, "The whole screen": the screen against the case's state baseline, judged by the stand-in runner alone, with what changes from run to run masked.
- The UI spec's Flow tab rule 2 (`docs/design-notes/vtium-config/ui-spec/heads-and-rules.md`): one click picks a part, so `Pick HDMI-A-1.` is one step.
