# How a person uses vtium-config: the UI spec

This spec says how a person does each task with vtium-config's full-screen tool, the TUI that `vtium config tui` opens. Each task is written in the person's words: what they want, where they start, each step as they would say it, and what they see once the task is done. The maintainer writes or approves each task's flow before anyone writes a test for it.

Each task then becomes an acceptance test case, a file under `crates/vtium-config/tests/acceptance/` that states the task's preconditions, steps and expected results in Given/When/Then form. The case is written before the code changes, so it fails at first. It passes once a change to the code makes the TUI follow the spec. Where the TUI and the spec differ, the TUI is what changes. [vtium-config in use](../index.md) shows the TUI as it is built today.

Each section below names a family of tasks, which matches a folder of acceptance test cases, and links the family's page. The first tasks are drafts from the maintainer's guidelines of 2026-12-16, and they wait for the maintainer's approval. A family without a page yet says what its page will hold. A task names its case once the case passes.

[Gaps in today's flow](gaps.md) reviews today's cases family by family. It lists each detour a case takes, such as Escape pressed before Ctrl+S, as a numbered question for the family's page.

## Rules on every screen

[Rules on every screen](every-screen.md) states once the rules that every task relies on, such as which key saves, how vtium's banner confirms Use, and how the person quits without saving. It also lists what each rule changes in the code, the records to amend first, and the cases whose steps change, so each card knows its first failing case.

## Looks

[Looks](looks.md) holds the tasks of the 13 cases under `looks/`, in which a person makes, changes, checks, tries and uses a look.

## Fonts

The page `fonts.md` will hold the tasks of the 5 cases under `fonts/`, in which a person activates a font file and uses it.

## Effects

The page `effects.md` will hold the tasks of the 3 cases under `effects/`, in which a person gives a look an effect, such as an amber tint.

## Displays and keyboards

[Displays and keyboards](heads-and-rules.md) holds the tasks of the 5 cases under `heads-and-rules/`, in which a person shows terminals on displays and types into them.

## Installing and putting back

[Installing and putting back](install-and-restore.md) holds the tasks of the 4 cases under `install-and-restore/`, in which a person saves, installs and puts back a configuration.

## References

- [ADR-1519](../../../architecture/project/ADR-1519-vtium-config-s-interface-work-is-acceptance-test-driven-a-ui-spec-states-each-task-in-a-person-s-words-an-acceptance-test-case-encodes-it-and-fails-first-and-a-card-makes-it-pass.md): the order of the work, from a task's prose to a failing case and a card that makes it pass, and the layout of this spec's pages.
- [ADR-1518](../../../architecture/project/ADR-1518-vtium-config-s-acceptance-test-cases-check-and-its-macros-act-an-acceptance-test-case-in-given-when-then-form-reads-the-screen-a-field-the-configuration-or-a-command-and-calls-the-macro-player-through-one-interface.md): the form of an acceptance test case.
