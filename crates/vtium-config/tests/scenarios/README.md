# The walk of vtium-config's rebuilt TUI

These tests drive the rebuilt TUI by script and check how it responds after every key. The TUI here is vtium-config-tui's App with the six tab crates' tabs, as the binary builds them. The tests drive `App::event` directly, with no terminal and no pty.

`sim.rs` holds the stand-ins. A stand-in terminal answers the questions at start, each font switch and each query, as a vtium console, a vtium console with `allow-font-ops` off, or another terminal. A stand-in machine answers Save, the editor, Read devices again and the install of a system font. Each runs on one of vtium-config-core's two fixtures: the screen map's machine, or the large machine. The App cannot be cloned, because it holds its tabs as trait objects. So the walk reaches a state again by starting a new TUI and pressing the keys that reach it.

## The map

The explorer in `explore.rs` starts the TUI on the screen map's machine, on the Flow tab where it opens, in each kind of terminal, at 80×25 and at 79×24. It reduces each state to a short abstract state, which `state.rs` defines. The abstract state names the kind of terminal, the node of the interface tree, and the tab under it. It also names the open question, by the row its yes hands back, so a path through one question cannot borrow another's answer. It says whether changes wait to be saved and whether a step waits to be undone.

What a tab highlights is read from the screen, since the `Tab` trait does not say. The abstract state keeps the group of the highlighted item, the first word of the heading above it, such as `Font` of `Font sets`. A menu's state keeps its highlighted item's place. A few key sequences, the seeds in `explore.rs`, reach items whose group does not tell them apart, and the walk explores from them too.

In every abstract state it reaches, the explorer tries every key of a fixed alphabet. The alphabet holds every key the key table names, and `z` for any other letter. It also clicks the frame's places, turns the wheel, and shrinks the terminal below the minimum size and grows it back.

The map is committed here, one file for each kind of terminal: `map-vtium.tsv`, `map-ops-off.tsv` and `map-other.tsv`. Each line is a transition: the state before, the key, the state after, and what the key caused. `change` is a change to the configuration, `install` is Save's privileged step, and `exit 0` is leaving. A key that leaves the state as it was and causes nothing has no line. The test fails when the explored map differs from the committed files, and names the lines that went and came. To write the map again after a change that moves it on purpose, run:

```sh
VTIUM_CONFIG_BLESS=1 cargo test -p vtium-config --test scenarios every_key
```

## The checks after every key

After every key, `checks.rs` checks the rules the records set:

- Every row is the terminal's width, and the screen has as many rows as the terminal.
- The action bar shows each labelled row of the node, on the bar or behind `[.] More`. Undo and Redo show only while there is a step to take. Search shows only where the node names search fields.
- Each button the bar places is on the bottom row as `[key] label`, and `[.] More` shows exactly when buttons are left out.
- Mouse reporting is on on every screen while the TUI runs, and off once it leaves.
- When the TUI leaves, the draft holds every change, so a quit loses nothing, and a vtium console draws its start font again.
- Revert's question says how many changes it drops.
- The shell and the open tab agree on the node, so the navigation module looks each key up in the rows of the screen the person sees.
- A key whose rows only move or do nothing changes nothing the person made and does not leave. Undo and Redo change the configuration where there is a step.
- The node the TUI is in is a node of the interface tree.
- Each key goes where `reference.rs` predicts, for the keys the tables decide whatever a tab holds.

After the walk, the test checks three more things. Every button a bar offers changes something in its node, at once or after a key that moves or a letter typed. Every supported node of the tree is a state the walk reaches. From every state, some key sequence leaves the TUI.

A failure names the scenario that shows it: the kind of terminal, the grid and the keys from the start, such as `vtium 80×25: 3 Down Enter`.

## Known defects and nodes that wait

`KNOWN` in `checks.rs` lists the defects the walk finds in files it does not own, each with its reason. The walk stays green while each shows, and fails once one no longer does, so the entry comes out with the fix. `WAITING` lists the supported nodes the walk cannot reach yet, each with its reason. The walk fails once it reaches one, so that entry comes out too.

## The tables

`tables.rs` reads ADR-1403's interface tree and key table by its own code, with the overlay of rows and nodes that ADR-1403 D11 adds, under vtium-config-widgets' `contract/`. It reads the files, not the compiled contract the TUI reads. Once the tables carry the overlay and its files go, it reads the tables alone.

`reference.rs` predicts where a key takes the person wherever the tables alone decide it. Examples are Tab, the digits, the Alt letters, F10, Ctrl-S, `q`, Ctrl-C, and Esc out of a level. The exhaustive walk compares every transition with the prediction.

## The property walk

`run.rs` presses random runs of the keys the reference can predict, in each kind of terminal. After every key it compares the node, the tab in front and the exit. proptest shrinks a failing run and prints it. The number of cases is a constant. `run.proptest-regressions` keeps each seed found once, with its shrunk run of keys, and a test of its own presses each recorded run as written.

## The macros

`macros/` holds macros, the `.vtmacro` files that `vtium config tui --macro` plays, and `macros/mod.rs` plays each one with the stand-ins of `sim.rs`, at 100×30 and at 80×25, as the port's loop asks vtium-config-tui's player for each step once the TUI rests. A macro plays on a scratch copy, so the stand-in Save installs the document as it stands. The first two are ADR-1208 D2's macros, with the fixtures' labels and without `Set Live`, since a test never runs live. `PLAYS_ON` names the machines each macro plays on. A failure names the macro, the line and the keys from the start.

## The acceptance test cases

`../acceptance/` holds vtium-config's acceptance test cases (ADR-1518), one `.case` file each in a folder for each type of task. Each case has three parts: `Given` sets up the machine, each `When` holds steps in the person's words, and each `Then` holds the checks that must hold after the steps above it, or after `Given` alone. [The use-case reader's README](../../../../tools/use-cases/README.md) describes the case format and the plan the reader writes for each case. `use_cases.rs` is the stand-in runner, which plays every plan as tier 3's runner plays it in its VM:

- The machine is a folder of the case's own, with the case's files under its `etc` and its fonts under the system's font folder `/usr/local/share/fonts`. vtium's own pointer pictures lie where the package installs them, `/usr/share/vtium/pointers.svg`, as in tier 3's guest. Its sysfs and udev database hold the case's displays and input devices: each display on a card at the PCI address of tier 3's guest's card, `pci-0000:00:01.0`, or on a virtual card with no path where the case says so. The person's home is a folder of its own. So is the person's runtime folder, `XDG_RUNTIME_DIR`, where an install run as the person checks a draft's new font sets.
- vtium-config is the real binary on a pty. It plays the plan's macro lines from a pipe as a live run, so Save and Use act on the case's machine, and debug mode writes the screen after each step. Save installs into the case's folder as the person, since the stand-in machine has no root, and the tests' stand-in for `vtium check-config` checks the draft. vtium-config runs in the machine's folder and names the configuration folder from there, so the console's control socket beside it, `run/tty5/control`, has a short path.
- The stand-in console of `sim.rs` sits on the pty's far side. It reads what vtium-config writes through vtium-term and refuses what the real console refuses: a font switch while `allow-font-ops` is off, a font set whose fonts are not active, and a grid request while `allow-window-ops` is off. It converts a size in points at the density `display-dpi` states, else at 96 DPI. A Save or an Install tries the new configuration on it through its control socket, as on a real console: the case's step `Press k on the console to keep the new configuration.` keeps it, and another key, or none within the trial's count, goes back, so nothing is installed. Use asks it for the trial of a look through the terminal, which it takes whether `allow-font-ops` is on or off. It draws the look at once and reports the trial's outcome to `trial:?`. A step such as `Press k on the console to keep the look.` keeps the look, and another key, or none within its countdown of 10 seconds, puts the console back. A restart of vtium makes it read the installed vtium.conf again.
- A command runs the real binary at the person's shell, once vtium-config has quit, and the runner keeps its exit status.
- A step that plays a macro by its name, `Play the macro refuse-builtin.`, reaches the runner as that macro's own lines in the plan, which it plays as it plays any macro line.

After each step, the runner judges the step's checks. A check of the screen reads the player's file of that step, and so does a check of the whole screen against its baseline. A check of a field reads the fields file the player writes beside it, and a check of the changes not saved reads the step file's top row, both through the reader's `judge_screen`. A check of the console reads the stand-in console, a check of a command's exit status reads the last command's, and a check of the files reads the case's machine through the reader's judge. A case stops at its first mismatch, and the failure names the case's line, the step, what the check found, the screen and the console's log. A case with a `waits-for` line is expected to fail, and the test fails once it passes.

vtium-config describes the case's fonts through the font helper beside its binary, so the run needs the helper built:

```sh
cargo build -p vtium-font-helper
cargo test -p vtium-config --test scenarios use_cases
```

`VTIUM_USE_CASE=looks/create` plays only the cases whose names begin with `looks/create`, and keeps each case's folder under the test target's temporary folder, in `use-cases/`.

### The screens' baselines

The check `the screen matches its baseline` compares the whole screen after its step with the case's state baseline for that step, `../acceptance/baselines/CASE/step-N.txt`, such as `looks/create-a-new-look/step-8.txt`. Its name is `CASE/step-N`. Only this runner judges it: tier 3's runner maps the case's devices onto its guest's, so its screens differ, and it skips the check.

What changes from run to run is masked, before the compare and in the stored file:

- The case's temporary folder becomes `<temporary folder>`, and where the screen cuts a path in it short with `…`, so does everything before the cut. The folder lies under the test target's temporary folder, whose path differs from one checkout and build folder to the next.
- The time of a version, as File › History and a version's sheet show it, becomes `YYYY-MM-DD hh:mm`. A case writes the version when it runs.

Two runs of every case, diffed, find no other difference.

`../acceptance/baselines/unapproved.tsv` lists each baseline the maintainer has not approved, one `NAME<TAB>why` a line. A listed baseline that moved is reported, with the rows that moved, and fails nothing. A baseline the list does not name is approved, and a move fails the case at the check's line, with the rows that moved. A missing baseline fails. To write each missing or moved baseline, and list each one it writes as unapproved, run:

```sh
VTIUM_CONFIG_BLESS=1 cargo test -p vtium-config --test scenarios use_cases
```

The use-case reader's tests fail on a baseline that no case's check names, and on a row of the list that names no baseline. The picture sheet, `make picture-sheet`, shows each unapproved baseline beside vtium-config's screens, where the maintainer approves it.

## The other tests

- `every_file_and_actions_item_is_routed` checks that every item of File and Actions, over every tab, reaches an action, and none is greyed out as not built yet.
- `the_searchable_tabs_and_the_tree_s_search_fields_agree` checks ADR-1206 D9 in both directions: a node with search fields belongs to a `Searchable` tab, and a `Searchable` tab searches a node with fields.
- `the_interface_tree_and_the_key_table_name_each_other` checks that the two tables and the overlay hold together, and that the explorer's alphabet holds every key a supported row of the key table names.
- `fields.rs` checks the player's field read on the six tabs, at 100×30 and at 80×25. A field is a label and its value in columns of their own, and the read takes nothing else. A line of a list, a heading, a card's title and a chain such as `proof → big → All displays` read as no field, and so do the lines of a menu open over the viewer. Each tab names the parts of its screen where it draws a list, a list inside a preview's box included, and the line where a field may show an empty value, because the screen alone cannot tell those apart. The UI spec's rule 14 on [every screen](../../../../docs/design-notes/vtium-config/ui-spec/every-screen.md) sets this.

## The screens

`screens.rs` draws each node the map reaches at 100×30 and at 80×25, on both machines. `walk.rs` finds the keys that reach each node on each size and machine. The map's abstract state stands for many screens, so a path read off the map alone can land on another screen. The walk therefore presses each path and keeps it for the node it reached. It takes keys before clicks, and the fewest keys among those. On the screen map's machine at 80×25 the walk starts from the start, with the explorer's seeds. On the other sizes and machines it keeps each of those paths that lands there, and looks for the rest one key past its seeds. The large machine's seeds step down its long lists to the font sets, the color schemes, the editor of a copied scheme and a font in the person's own folder. `NOT_ON` lists the screens a machine does not have, each with its reason, and their snapshot says so.

The keys must reach the node the snapshot names, and a failure names the keys. Each row must be the screen's width. At 80×25 the keys that reach the node at 100×30 must reach the same node, and the bar must keep every button of 100×30, on it or behind More. Without color, a cell set apart by color alone must keep an attribute. A cell in a 24-bit color is exempt. It is a sample of a color scheme, such as a scheme's sample line on its background, since the TUI draws its own marks in the sixteen colors.

Each node's four screens are a text snapshot under `snapshots/`, each followed by the grid of its attributes without color. The snapshots are baselines, unapproved until the maintainer approves the layout. To write them again, run:

```sh
VTIUM_CONFIG_BLESS=1 cargo test -p vtium-config --test scenarios every_screen
```

## The two runs

`every_key_in_every_state_keeps_the_rules` is the 0-switch run: every key in every state once, with every check after every key. It runs with the crate's tests.

`every_pair_of_keys_through_questions_typing_and_leaving_keeps_the_rules` is the 1-switch run. It tries every key after each transition into a question or into typing, and `q` and Ctrl-C after every transition. It needs a release build to run in seconds, so it runs at the end of a card that changes the TUI:

```sh
cargo test --release -p vtium-config --test scenarios -- --ignored
```

References:
- ADR-1516 D1, D4 and D9: the stand-in runner of the use cases, what each check reads, and the refusals of the stand-in console.
- ADR-1518 D2, "The whole screen": a case's screen against its state baseline, judged by the stand-in runner alone, with what changes from run to run masked.
- ADR-1503 D10 and D11: a baseline written from vtium's own output waits for the maintainer's review, and an unapproved baseline is compared and reported and fails no run.
- ADR-1206 D5: how the TUI is judged, the exhaustive walk, the property test and the screens' snapshots.
- ADR-1206 D9: the trait and the interface tree agree.
- ADR-1403 D11: the action bar, the menus, the mouse, quitting at once, and Revert's question.
- Decision 130 of 2026-11-27: the map is the measure of the keys each action takes.
