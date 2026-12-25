# How a person uses vtium-config: the UI spec

This spec says how a person does each task with vtium-config's full-screen tool, the TUI that `vtium config tui` opens. Each task is written in the person's words: what they want, where they start, each step as they would say it, and what they see once the task is done. The maintainer writes or approves each task's flow before anyone writes a test for it.

Each task then becomes an acceptance test case, a file under `crates/vtium-config/tests/acceptance/` that states the task's preconditions, steps and expected results in Given/When/Then form. The case is written before the code changes, so it fails at first. It passes once a change to the code makes the TUI follow the spec. Where the TUI and the spec differ, the TUI is what changes. [vtium-config in use](../index.md) shows the TUI as it is built today.

Each section below names a family of tasks, which matches a folder of acceptance test cases, and links the family's page. The first tasks are drafts from the maintainer's guidelines of 2026-12-16. The rest are the steering session's calls on the gaps' questions, which the maintainer can override. Every task waits for the maintainer's approval. A task names its case once the case passes, and names its hero shot, the screen where it ends (ADR-1521 D10).

[Gaps in today's flow](gaps.md) reviews today's cases family by family. It lists each detour a case takes, such as Escape pressed before Ctrl+S, as a numbered question for the family's page.

## Rules on every screen

[Rules on every screen](every-screen.md) states once the rules that every task relies on, such as which key saves, how vtium's banner confirms Use and how the person quits without saving. It also sets how a screen lays out its text. It also lists what each rule changes in the code, the records to amend first, and the cases whose steps change, so each card knows its first failing case.

## Looks

[Looks](looks.md) holds the tasks of the 13 cases under `looks/`, in which a person makes, changes, checks, tries and uses a look. Its other tasks remove, copy, rename and undo.

## Fonts

[Fonts](fonts.md) holds the tasks of the 5 cases under `fonts/`, in which a person activates a font file and uses it. Its other tasks turn a font off, preview it, find it and install it.

## Effects

[Effects](effects.md) holds the tasks of the 3 cases under `effects/`, in which a person gives a look an effect, such as an amber tint. Its other tasks show, take off and try one.

## Displays and keyboards

[Displays and keyboards](heads-and-rules.md) holds the tasks of the 5 cases under `heads-and-rules/`, in which a person shows terminals on displays and types into them.

## Installing and putting back

[Installing and putting back](install-and-restore.md) holds the tasks of the 4 cases under `install-and-restore/`, in which a person saves, installs and puts back a configuration. Its other tasks stop, revert and let a trial run out.

## Fonts and looks

[Fonts and looks](fonts-and-looks.md) holds the task that crosses both families, in which a person names a font and the console draws it. It sets what each screen of a font and a look shows and what waits behind More, and how vtium-config resolves a font's name. It also maps each finding of the maintainer's walk of 2026-12-17 to its change, and records the maintainer's decisions.

## Build order

The code cards below build the spec, in this order. Each card fits one agent. Its first commit rewrites or adds the cases it names, and the author watches them fail (ADR-1519 D3). Its last commit makes them pass. A card that adds a command runs it through the code its TUI action runs (every screen rule 9). Rule numbers are those of [Rules on every screen](every-screen.md), and a family and number name a question of [the gaps](gaps.md).

1. **Save from every screen.** Rules 2, 3 and 12's Save result, and looks 7 and 8. Cases first: rule 2's seven cases and `looks/let-programs-resize-the-console-s-grid`, then the new `install-and-restore/save-with-nothing-changed` and `install-and-restore/save-over-a-vtium-conf-changed-elsewhere`. No command: Save is `install`.
2. **Quit, Ctrl+C and the draft.** Rules 1, 7 and 10. Cases first: rule 7's five cases, and the new `install-and-restore/stop-with-ctrl-c`. No command: Quit and discard is `revert`.
3. **New's default name.** Rule 8. Cases first: rule 8's seven cases, and the new `looks/give-a-new-look-a-name-another-look-has`. No command.
4. **A task at the shell starts at the shell.** Every screen 7, in the use-case runner. Cases first: the four cases whose first step is "Press q to quit.". No command.
5. **vtium's one trial.** Rules 4 and 5 on vtium's side. One trial serves the request in the terminal and the control socket, and vtium counts every countdown. The banner names no program, and `trial:?` and the socket report kept, reverted or timed out. A confirmed Use lasts until logout, allow-font-ops stops no trial, and root's grant goes. Tests first: vtium's own trial tests, seen failing, since no case of vtium-config's reaches vtium alone. No command.
6. **Use in the TUI.** Rules 4, 5 and 6 on vtium-config's side, and fonts 7 and 8. `u` asks for the trial, reads its outcome, and makes or takes back its change. Cases first: rule 4's cases, `looks/use-a-bigger-font-on-the-console`, and the new `install-and-restore/let-a-trial-run-out` and `effects/try-an-effect-before-saving`. `fonts/turn-on-use-with-allow-font-ops-off` goes. No command.
7. **Use from the command line.** Rules 5 and 9. Case first: the new `looks/use-a-look-from-the-command-line`. Command: `vtium-config look use NAME`, and `use-frit` goes.
8. **Save's install through the one trial.** Rule 5's install, and installing and putting back 11. `apply` stops counting, and Save skips the trial when the session runs every change already. Case first: `looks/use-a-look-that-no-terminal-uses`, whose second `k` leaves. No command.
9. **Keys where the screen offers them.** Rule 11, and every screen 2 and 9. Cases first: the cases of every screen 2 and 9 in the gaps, and `looks/change-the-font-set-of-a-look`. No command.
10. **Reaching a line, and closing what a step opened.** Rules 12 and 13, fonts 2, 3 and 6, and installing and putting back 1 to 3. Cases first: the six cases of every screen 8, `fonts/check-if-the-built-in-font-can-be-turned-off`, `fonts/activate-a-font-file-and-install-it`, `install-and-restore/check-for-an-earlier-vtium-conf` and `install-and-restore/put-back-the-vtium-conf-from-before-an-install`. No command.
11. **Fields.** Rule 14, looks 11, fonts 10, effects 1 and 2, and displays and keyboards 5. Cases first: `looks/check-which-terminal-uses-a-look`, `effects/check-which-effect-a-terminal-shows`, `effects/give-a-look-a-vtlook` and `heads-and-rules/label-a-display`. No command.
12. **The layout.** Rules 15 to 18. Checks first: the 14 screens that the first words review flagged, which the layout check flags until the card fixes them. No case changes, and no command.
13. **The Looks tab.** Looks 3, 4, 5 and 9. Cases first: `looks/choose-the-pointer-theme-of-each-look`, `looks/check-a-look-s-font-set`, `looks/try-a-size-of-a-look-on-the-console` and `looks/make-a-font-set-from-a-font-for-each-role`. No command.
14. **The Fonts tab.** Fonts 1, 4 and 5. Case first: `fonts/check-if-the-built-in-font-can-be-turned-off`, with the console drawing the built-in font. No command.
15. **The Flow tab.** The Flow tab's rules 1 to 3, and displays and keyboards 2. Cases first: `heads-and-rules/set-up-a-private-kiosk-with-two-screens`, `heads-and-rules/show-a-terminal-on-a-display`, `heads-and-rules/show-two-displays-in-one-terminal` and `heads-and-rules/show-a-terminal-on-a-display-that-reports-no-edid`. No command: the policy is `set policy`.
16. **Routes and labels from the command line.** Rule 9, and displays and keyboards 7, 8, 10 and 11, with the route's trial through sudo. Cases first, all new: `heads-and-rules/change-the-parts-of-a-route`, `heads-and-rules/remove-a-route`, `heads-and-rules/try-a-route-before-adding-it` and `heads-and-rules/label-a-keyboard`. Commands: `vtium-config route` with `add`, `set`, `rm` and `use`, and `vtium-config label`.
17. **Looks and font sets from the command line.** Rule 9, and looks 16 and 18. Cases first, both new: `looks/copy-a-look` and `looks/change-the-fonts-of-a-font-set`. Commands: `vtium-config look copy`, `copy-frit`, `rename-frit` and `edit-frit`.
18. **Color schemes and a look's keys from the command line.** Rule 9, looks 19 and effects 5. Cases first, both new: `looks/give-a-look-a-color-scheme` and `effects/take-the-effect-off-a-look`. Commands: `vtium-config scheme` with `add`, `copy`, `rename`, `rm` and `set`, and `look set --unset`.
19. **Undo and fixes from the command line.** Rule 9, looks 20 and installing and putting back 8. The draft keeps its undo steps beside it, so a command can take back a change that the TUI made. Cases first, both new: `looks/undo-a-change` and `install-and-restore/undo-a-restore`. Commands: `vtium-config undo`, `redo` and `check --fix`.
20. **Cases for what the TUI already does.** Looks 15 and 17, fonts 11 to 14, effects 4, displays and keyboards 9, and installing and putting back 6 and 7. Each new case may pass at once, so its author watches it fail on a defect planted in a copy of the code. No command.
21. **One question at every check.** Rule 19 (the maintainer, 2026-12-17). Case first, new: `install-and-restore/save-anyway-with-a-problem`, which reads the problem through `[p]`, fixes it through `[e]`, and saves. The cases whose Save meets the check today change with it. Commands: the prompt of `vtium-config edit`, `install`, `--install` and `restore --apply`. `apply`, which runs as root, asks nothing and names `install`.

Cards 1 to 3 rewrite some of the same cases, so they run one after another, and card 4 can run beside them. Card 5 comes before cards 6 to 8 and 16, and card 6 before cards 7 and 8. Two cards in one wave never rewrite the same case.

The maintainer approved [Fonts and looks](fonts-and-looks.md) and took its decisions on 2026-12-17. Its cards come next, numbered from 22. They also rewrite the tasks that the page lists under [What changes on the other family pages](fonts-and-looks.md#what-changes-on-the-other-family-pages).

## References

- [ADR-1519](https://github.com/vtium/vtium/blob/main/docs/architecture/project/ADR-1519-vtium-config-s-interface-work-is-acceptance-test-driven-a-ui-spec-states-each-task-in-a-person-s-words-an-acceptance-test-case-encodes-it-and-fails-first-and-a-card-makes-it-pass.md): the order of the work, from a task's prose to a failing case and a card that makes it pass, and the layout of this spec's pages.
- [ADR-1518](https://github.com/vtium/vtium/blob/main/docs/architecture/project/ADR-1518-vtium-config-s-acceptance-test-cases-check-and-its-macros-act-an-acceptance-test-case-in-given-when-then-form-reads-the-screen-a-field-the-configuration-or-a-command-and-calls-the-macro-player-through-one-interface.md): the form of an acceptance test case.
