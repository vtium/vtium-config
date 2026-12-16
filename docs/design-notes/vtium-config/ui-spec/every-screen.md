# Rules on every screen

These rules hold on every screen of vtium-config's TUI. Each task of the spec relies on them and does not repeat them. A rule that holds only on one family's tabs sits on that family's page, as the Flow tab's rule does on [Displays and keyboards](heads-and-rules.md).

The maintainer set these rules on 2026-12-16, in seven statements given one after another, each refining the ones before. [Gaps in today's flow](gaps.md) marks each question that a rule settles.

## The rules

1. **vtium-config opens the configuration that is installed.** When vtium-config starts, it loads the current configuration, /etc/vtium/vtium.conf, for editing. A configuration can hold several looks, so the person can go through them and use one (rule 4). From then on, each change the person makes is a change that is not saved.
2. **Ctrl+S opens Save's review from any screen, at any time.** The person presses Ctrl+S, or chooses File › Save…, wherever they are: on a tab, a card, a form, a font's line or a Settings group. No Escape comes first. The review shows what saving changes, and Ctrl+S or Enter there confirms it. Save opens and saves even when nothing changed since the last save. vtium-config never answers "Nothing to save", or that the configuration is saved already.
3. **Save writes what vtium-config shows.** Save means what vtium's dictionary says: it checks the configuration and installs it as /etc/vtium/vtium.conf, with the font sets and fonts it changes. When vtium.conf changed outside vtium-config, confirming the review installs what vtium-config shows in its place. Save asks nothing about the change on disk. History keeps the file that Save replaced as a snapshot, so the person can restore it. A change is **not saved** while vtium-config holds it and the installed file does not.
4. **Use applies a change to the running session, and vtium's banner confirms it.** Use applies a change, such as a look, to the running session at once. vtium then shows its banner across the top of every display, with a countdown, as its live trial does today. `k` confirms the change. Any other key puts the session back at once, and so does the end of the countdown. A change that is not confirmed leaves the configuration as it was. A confirmed change stays in the running session, and the configuration changes to use it, as one change that is not saved. For a look, the change gives the look to the console's display group. vtium-config names it in one line, such as "The look of display group console changed to big." vtium-config asks nothing of its own: it has no "Keep this look?" question and no Keep step. The Flow tab's live trial of a route, on `p`, already confirms in vtium's banner, and follows this rule too.
5. **Use is one action, whichever program asks for it.** Use from vtium-config's TUI and Use from its command line are the same action, with the same banner. The banner and vtium's other on-screen notices belong to vtium. vtium-config is one client of vtium among others, so it has no path, exemption or banner of its own.
6. **Save and Use are two actions.** Save stores the configuration. Use applies a change to the running session. Saving a look gives it to no display group, and using a look installs nothing. Each action has a label of its own, and no label names one action for the other. [Looks](looks.md#saving-a-look-and-using-a-look) says which key is Use.
7. **The person can always quit without saving.** q, or File › Quit, quits from any screen where q is not typed into a field, with no Escape first. With nothing that is not saved, vtium-config quits at once. Otherwise it asks one question, which names each change on its own line and offers three choices:
    - `[s] Save now` opens Save's review, and vtium-config quits once the save goes through.
    - `[q] Quit and discard` drops every change that is not saved and quits.
    - `[Esc] Go back` returns to the screen the person was on, and nothing changes.

    The keys follow today's quit question, and the strings editor gives the question its words later. Quit and discard leaves the running session with what it uses. A Use that the person confirmed stays for that session only. The configuration file stays as it was installed, and every new session starts from the saved configuration. The draft, vtium-config's file of the changes that are not saved, drops them too, so it is the installed file again, as Revert to saved makes it. At the question, Ctrl+C closes it as Esc does, as today.
8. **New gives what it makes a default name.** A new look, font set, color scheme or display group has a name from the moment New makes it, such as new-look or display-group-1. The person keeps that name or types another. Typing replaces the default name whole, so no step erases it. When the name the person keeps belongs to another of the same kind, vtium-config says so and offers to rename. Save checks the names the same way before it saves.

## What changes

Each rule differs from vtium-config or vtium as built today. The card that builds a rule makes these changes.

- **Rule 1.** Today the TUI opens the draft, which keeps the changes of the last run across a quit (ADR-1403 D11, "The draft is invisible"). After rule 7, no quit leaves changes in the draft, so a start opens the installed file.
- **Rule 2.** Today Ctrl+S with nothing changed says "Nothing to save." (`crates/vtium-config-tui/src/save/mod.rs`, fn `open`), and File › Save… is greyed out with "nothing to save" (`crates/vtium-config-tui/src/menus/file.rs`). A look's card, a display group's card and a Settings group offer no Ctrl+S.
- **Rule 3.** Today Save offers Update, Overwrite and Revert when the installed file changed on disk (ADR-1403 D8). `vtium-config install` keeps its refusal and its `--overwrite`, since the rule speaks to Save in the TUI.
- **Rule 4.** Today `u` runs a trial of vtium-config's own (`crates/vtium-config-tui/src/live/using.rs`). It names the font in OSC 50 forms of its own, `trial:SIZE:NAME`, `keep:NAME` and `back:NAME`, and asks "Keep this look?" on its message row while it counts 10 s. vtium shows no banner for it, and ends such a trial by itself only after 30 s (`TRIAL_MAX` in `crates/vtium/src/app/trial.rs`). Enter keeps the look and opens Save's review (`crates/vtium-config-tui/src/app/keep.rs`). Leaving vtium-config gives the console back the font it drew at the start (ADR-1201 D4, "Giving the console back"). Under rules 4 and 7, a confirmed Use stays for the session instead.
- **Rule 4, the banner.** vtium's banner exists today for two trials of a staged configuration, which `crates/vtium/src/app/conf_trial.rs` runs and ADR-1401 D12 decides. Save's install runs `trial`, whose banner reads "Live trial of a new configuration. Press k to keep the configuration, or any other key to go back." The Flow tab's live trial of a route, on `p`, runs `preview`, whose banner reads "Live trial of a change. Press k to keep the change in vtium config, or any other key to drop the change." Both words live in `crates/vtium/src/notice/words.rs`. A `preview` always goes back, even after `k`, and a `trial` keeps a configuration only until /etc/vtium holds it. A confirmed Use keeps a change that is not installed for the rest of the session, which neither does today.
- **Rule 5.** vtium treats vtium-config apart from other clients in six places:
    - The OSC 50 forms of rule 4 exist for vtium-config's Use. Any program may send them, but their question and countdown are vtium-config's, not vtium's banner.
    - The banner of a `preview` names vtium-config ("keep the change in vtium config", fn `preview` in `crates/vtium/src/notice/words.rs`), and only vtium-config's trial of a route shows it.
    - vtium-config's `apply` counts a trial's first 10 s and sends `revert`, while vtium counts only its own 30 s limit (`TRIAL_COUNT` and `TRIAL_LIMIT` in `crates/vtium/src/app/conf_trial.rs`). vtium counts a preview's 10 s itself.
    - A trial's connection ends with `installed`, a line that vtium-config sends once it has written /etc/vtium (`crates/vtium-settings/src/control.rs`).
    - Only `sudo vtium-config apply` stages a candidate, and vtium takes `trial` and `preview` from root alone. Root's grant for a trial of a font that is not active also comes through `apply` (`crates/vtium/src/trial_grant.rs`).
    - Once Save's reload applies a kept look, vtium-config resets the console's colors itself (`crates/vtium-config-tui/src/app/keep.rs`).
- **Rule 5, the command line.** Today these commands apply a change to the running console. `vtium-config install`, `vtium-config restore --apply` and a command's `--install`, such as `vtium-config set --install`, run vtium's banner through `apply` when they change vtium.conf or the batch. `vtium-config use-frit NAME` switches the console's font for the session, with no banner. `vtium reload --vt N` applies the installed file, with no banner. `vtium display-group active NAME` and `vtium identify` change what the displays show and leave the configuration alone. No command uses a look, so the command line gains Use, with the same banner.
- **Rule 7.** Today q asks "N changes are not saved. If you quit, the draft keeps them.", with `[s] Save, then quit  [Esc] Cancel  [q] Quit`. Its q keeps the changes in the draft for the next start, and Ctrl+C and the signals quit without asking (ADR-1403 D11).
- **Rule 8.** Today New fills the name line with new-look, and typing adds to it, so each case erases the name first. A font set's form refuses a name another set has (`crates/vtium-config-tab-looks/src/forms/set_name.rs`), and offers no rename.

## Records to amend before code

The card that builds each rule amends these records first, as the root AGENTS.md asks in "The record comes first".

- ADR-1403 D8, "When the installed file changed on disk": Save writes what vtium-config shows, in place of Update, Overwrite and Revert (rule 3).
- ADR-1403 D8, "Save: the review, then sudo once", its note of 2026-11-29: no Keep opens the review, and the review opens with nothing changed (rules 2 and 4).
- ADR-1403 D11, "One flow for every change", the bullet "The draft is invisible": no quit leaves changes in the draft (rules 1 and 7).
- ADR-1403 D11, "Quitting, Ctrl-C and the signals", and its note of 2026-11-29: one question names each change, and q discards. This reverses the note's rule that the draft keeps the changes (rule 7).
- ADR-1403 D11, "The live trial is a preview, never a change", and its note of 2026-11-29: Use confirms in vtium's banner, and makes a change (rule 4).
- ADR-1403 D7, the preview of a tagged path: a confirmed route stays in the running session (rule 4).
- ADR-1403's key table, `ADR-1403-keys.tsv`: Enter on "Keep this look?" goes (rule 4).
- ADR-1201 D4, its notes of 2026-11-28 and 2026-11-29: Use sends no OSC 50 trial form, asks no question of its own, and opens no Save (rules 4 and 5).
- ADR-1201 D4, "Giving the console back", and its notes of 2026-11-28 and 2026-11-29: leaving gives back only what nobody confirmed (rules 4 and 7).
- ADR-1401 D12, the `preview` row and "After `k`, the candidate runs until `/etc/vtium` holds it": vtium keeps a confirmed change for the session without /etc/vtium holding it (rule 4).
- ADR-1401 D12, the countdown, `installed`, root alone, and the preview's words: vtium counts every banner itself, and the banner names no client (rule 5).
- ADR-1205 D4, its note of 2026-11-30: root's grant for an OSC 50 trial goes or changes with the OSC 50 forms (rule 5).
- ADR-1407's commands, `ADR-1407-commands.tsv`: a command that uses a change, and `use-frit`'s switch with no banner (rule 5).

## What changes in the cases

Each rule changes the steps of the acceptance test cases below, under `crates/vtium-config/tests/acceptance/`. The first card for a rule rewrites these cases in its first commit and watches them fail, as ADR-1519 D3 asks. A rule that no case covers today gets a new case in its card's first commit, under the name the table gives. No case changes in this page's commit.

| Rule | Cases whose steps change | Steps | New cases |
|---|---|---|---|
| 1 | none | Rule 7's cases cover the draft after a quit. | none |
| 2 | effects/give-a-look-a-vtlook, fonts/activate-a-font-file-and-install-it, fonts/turn-on-use-with-allow-font-ops-off, looks/choose-the-pointer-theme-of-each-look, looks/let-programs-resize-the-console-s-grid, looks/make-a-font-set-from-a-font-for-each-role, looks/make-a-look-and-use-it-on-the-console | The Escape before Ctrl+S leaves: steps 4, 5, 7, 7, 4, 12 and 13. The two presses of Ctrl+S, review and confirm, stay. | install-and-restore/save-with-nothing-changed |
| 3 | none | | install-and-restore/save-over-a-vtium-conf-changed-elsewhere |
| 4 | looks/use-a-look-that-no-terminal-uses, looks/use-a-whole-look-on-the-console, looks/try-a-size-of-a-look-on-the-console, install-and-restore/leave-after-using-a-look-without-saving, fonts/turn-on-use-with-allow-font-ops-off | "Keep this look?" and Enter leave each case, and `k` or another key in vtium's banner takes their place: steps 10 to 12, 10 and 11, 8 and 9, 8 to 10, and 3. In the first case, the one Ctrl+S that Keep's review took becomes two, review and confirm. The checks that the console received `trial:` forms go. Use no longer passes through OSC 50, so allow-font-ops no longer stops it, and fonts/turn-on-use-with-allow-font-ops-off goes or is rewritten by fonts 8's answer. | none |
| 5 | none | | looks/use-a-look-from-the-command-line |
| 6 | none | The rule fixes the labels. | none |
| 7 | looks/use-a-bigger-font-on-the-console, heads-and-rules/set-up-a-private-kiosk-with-two-screens, install-and-restore/leave-after-using-a-look-without-saving, install-and-restore/save-on-quit-and-install-from-the-command-line, looks/let-programs-resize-the-console-s-grid | The Escape before q leaves, and the second q becomes a choice of the three: steps 8 to 10, 12 and 13, 11 and 12, 13 to 15, and 12 and 13. The question's check names each change. Quit and discard leaves nothing in the draft, so the checks after the quit change too. The two cases that run `vtium-config install` after the quit choose Save now instead, and that step leaves. | none |
| 8 | install-and-restore/leave-after-using-a-look-without-saving, install-and-restore/save-on-quit-and-install-from-the-command-line, looks/create-a-new-look, looks/make-a-look-and-use-it-on-the-console, looks/use-a-bigger-font-on-the-console, looks/use-a-look-that-no-terminal-uses, looks/use-a-whole-look-on-the-console | "3. Erase the name." leaves each case. looks/make-a-font-set-from-a-font-for-each-role keeps its steps, and its Name line shows a default name in place of a hint. | looks/give-a-new-look-a-name-another-look-has |

The Flow tab's rule on [Displays and keyboards](heads-and-rules.md#rules-on-the-flow-tab) changes heads-and-rules/set-up-a-private-kiosk-with-two-screens: steps 12 to 14 quit vtium-config and run `vtium-config set policy closed`, and become a step on the Flow tab.

In all, rule 2 changes 7 cases, rule 4 changes 5, rule 7 changes 5, rule 8 changes 7, and the Flow tab's rule changes 1. These are 15 cases in all, since some cases change under several rules. Rules 2, 3, 5 and 8 add 4 cases.

## References

- [ADR-1519](../../../architecture/project/ADR-1519-vtium-config-s-interface-work-is-acceptance-test-driven-a-ui-spec-states-each-task-in-a-person-s-words-an-acceptance-test-case-encodes-it-and-fails-first-and-a-card-makes-it-pass.md) D3 and D5: the page of rules on every screen, and the card's first commit that rewrites a case.
- [ADR-1401](../../../architecture/platform/ADR-1401-heads-a-terminal-per-physical-display-placed-by-a-first-match-ruleset.md) D12: vtium's trial, its banner and the control socket.
- [The UI spec](index.md): how a task is written and approved.
