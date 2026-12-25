# Fonts and looks

A person who wants a font on the console thinks of the font by its name. This page holds the task that starts from that name and ends with the console drawing the font. It also holds the rules that let the task cross vtium's layers without the person naming them. The [rules on every screen](every-screen.md) hold in each task, rule 20 above all.

The maintainer approved this task on 2026-12-17 after trying it in a shared terminal. On 2026-12-18, a second walk on padnoir narrowed the list of fonts in Looks (decision 12).

## The problem

On 2026-12-17 the maintainer tried vtium-config by hand, playing a person who wants the console in a font they know by name, Cascadia Code NF. The maintainer found it "both overwhelming and detailed and actually doesn't allow me to do what I want". In their words: "Think about what the user wants: just to define a font 'Cascadia Cove NF' and use it. Instead I'm being pushed around by the UI to install fonts, can't save for various reasons, a giant list of fonts in looks (what do I do with it?)."

Each card that built the TUI passed its cases, and each screen is right about its own layer. The TUI gives each of vtium's layers a screen of its own. The layers are the font file, the active fonts, the font set's roles, the look, the display group, and root's install with its trial. The person's task crosses all of them, and no screen speaks for the task. So the person carries the model in their head. The maintainer again: "we need enough to be informed, but every single detail is actually why we have a TUI — to make it easy to cover 80 percent."

## How do I switch my console to a font I name?

The person wants Cascadia Code NF at 14 pt on the console. In this example the font is already active.

1. **Find the look.** The person goes to the Looks tab. The look that the console draws comes first, marked "this console", and the highlight starts on it. Each look's line gives its font and size in words, such as "Terminus 16 pt". The person presses Enter, and the look's card opens.
2. **Pick the font by its name.** The person chooses Text font and types "cascadia code nf". The picker lists only active text fonts, including those activated in the draft. The picker and the role lists omit hidden families until the person presses Ctrl+A. Pressing it again excludes them. The search keeps its text either way. The picker shows the closest matches first and previews the highlighted font beside the list. Enter chooses Cascadia Code NF.
3. **Pick a size.** The person chooses Size. The list shows each size with the grid it gives on the console, such as "14 pt  120×40", as [the size task](looks.md#i-want-to-try-a-size-of-a-look-on-the-console) has it. The person picks 14 pt.
4. **Use it, and keep it.** The person presses u. The console draws the look at once, and vtium's banner counts down. The person presses k, so the console keeps the look until they log out (every screen rule 4).
5. **Save.** The person presses Ctrl+S. Save lists the changes to My-Look and the console's display group. Ctrl+S confirms the review, and Save asks for root through sudo. The console already draws every change, so Save installs with no second banner (every screen rule 5).

vtium-config finds or makes a font set for the chosen family. Use gives the look to the console's display group (every screen rule 4). The person never has to name a font set, role, or display group.

When the console draws a built-in look, such as `default`, the first change copies it under a name of the person's own. The message row says so in one line. A built-in look stays as it is.

**When the font is not ready.** The person opens the [Fonts tab](fonts.md) to find the family and see its state. Enter opens the family's card. The following choices apply to a family whose regular face covers every printable ASCII character.

| State in Fonts | What it means | How to use the font |
|---|---|---|
| active | Installed for everyone and active | The person can choose the font in Looks. |
| system | Installed for everyone but inactive | Space activates the family in the draft. The person can then choose the font in Looks. |
| user | vtium needs a system copy (ADR-1205 D4) | Space activates the family and adds the copies for everyone to the same change. Save lists the copies. Save installs the files before the console can try them. |

The list counts active families in the open configuration. A family waiting for Save to copy a file reads "active on save". The person can choose it in Looks while editing.

**From the command line.** `vtium-config look set My-Look --font "Cascadia Code NF" --size 14` makes the same change as steps 2 and 3. The command can also activate an installed font. `vtium-config look use My-Look` is step 4, and `vtium-config install` is step 5.

**Hero shot:** the console at 80×25 drawing Cascadia Code NF after Save. The look's card shows the font, the size and a sample, and the message row says that the configuration is saved.

The cases are `looks/switch-the-console-to-a-font-i-name.case` and `looks/switch-the-console-to-a-font-from-the-command-line.case`.

## What vtium-config does behind the task

Every layer stays, and vtium-config fills it in the person's place:

- **The font set.** When the person picks a font, vtium-config looks for a font set whose text font is that font and whose fonts are all installed. A catalog set, such as `caskaydia-cove`, or a set of the person's own can be one. When no set fits, vtium-config makes one named for the font, such as `cascadia-code-nf`. It adds the layers that ADR-1204 D6 gives a set: `nerd-symbols`, unless the font is a Nerd Fonts build, then `noto-emoji` and `unifont`, each where its fonts are installed. The set is a file like any other, so it says where every glyph comes from (ADR-1204 D10).
- **The active fonts.** The Fonts tab and the command line can activate a family's Regular, Bold, Italic, and Bold Italic files when assigning the font. The Text font shortcut offers a family once those files are active and the regular face covers every printable ASCII character. The font set editor accepts an upright face for Regular in any writing system. vtium-config may also activate the font set's layer files (decision 4).
- **The display group.** Use gives the look to the console's display group, as one change that is not saved (every screen rule 4).
- **The state of each font.** One function in vtium-config-core gives a font's state, the one that ADR-1205 D4 describes under "Fonts a configuration uses but has not activated". The Looks tab, a look's card, the picker, the Fonts tab, Save's review and `vtium-config check` all read it, so no two screens disagree.

## The screens

Each screen shows enough to decide its step (every screen rule 20). The person can open a form or use More, Edit as text, or the commands for details (every screen rule 9).

| Screen | What it shows | Details on request |
|---|---|---|
| A look's card | Used by, Name, Font set, Text font, Size, Color scheme, Effects, More details, and a sample. Enter on Used by makes this look the console's look in the draft. `[u] Try it now` appears on a vtium console. | More details opens the pointer theme, the smallest cell, and the fonts by role. `[e] Edit set` opens the [role editor](looks.md#how-do-i-change-the-fonts-of-a-font-set). |
| The Looks tab | The console's look comes first, marked “this console”. The preview names the display groups, font set, and text font. Font sets, color schemes, and pointer themes follow the looks in a section that starts open. | `[s] Test card` on a look or font set cycles through a shell, text styles and controls, symbols, and writing systems. Move to another item to compare the same page. `[n] New font set` on a set opens the form. `[e] Edit roles` in the set's detail edits it. |
| The font picker | A search line, ready text fonts with the closest matches first, and a sample of the highlighted font. The Fonts tab handles activation and installation. | The font sets that hold the font and the other variants of a Nerd Fonts family (decision 6). |
| The Fonts tab | Families grouped by feature, by writing system, or by both in either order. Each group expands in place. A family shows its state and a sample for the selected group. | `[s] Sample` switches between the group and terminal samples. File types opens ADR-1205 D2’s tree by file type and class, with activation counts and trust details. |
| A font's card | A sample, styles, state, and the looks that use the family. A family eligible for Text font offers `[u] Use in a look`, with the console's look first. | `[s] Sample` switches samples as it does in the list. The files of the family, each with its path, size, and trust check. Each style has its own activation and installation actions. |
| The top row | the draft's name, one count of the changes the person made, and the count of problems | the count of lines that differ from the installed files, which Save's review gives under More |
| Save's review | each change in the person's words, one line each, such as "The look My-Look uses Cascadia Code NF at 14 pt."; one line for the activations, "4 font activations"; one line for the files Save installs, "1 font set"; the problems, one sentence each; and the command that Save runs under sudo | the activations, one by one, and the files Save installs, each with its path: the line that counts them opens to list them. The changes as lines of vtium.conf and of the active fonts list. |
| The check on the command line | each problem on a line of its own, with what fixes it, and one summary line, such as "vtium.conf: 1 problem."; and each key vtium does not read, without `--verbose`, naming the key it likely meant, such as "sorce is not a key vtium reads; did you mean source?" | the notes and the warnings that need no action, under `--verbose`, and the check of every font set on the machine, under `check --all` |
| A problem, in the TUI | one sentence in the person's words, such as "My-Look uses CaskaydiaCove Nerd Font Mono, which is not installed.", and the key that fixes it, such as `[f] Use CaskaydiaCove Nerd Font` | the file, line and key the problem comes from, and the check's own words |
| A question | the question in one sentence, and its choices | why vtium-config asks, in a sentence the person opens with `[?] Why` |

The steering session's proposal moved Effect behind More, as it moved the pointer theme. This draft keeps Effect on the card, because [Effects](effects.md) gives it six tasks of its own (decision 8). It also adds the top row and a question, which the walk met too.

## Font names

A person types a font's name the way they know it, and a font file carries more than one name. vtium-config resolves the name through the same match that vtium's font helper uses, `names::matches` in `crates/vtium-font-helper/src/names.rs`. So whatever vtium-config resolves, vtium draws.

- **Every name a file carries.** A font file's family has a full name and, often, a short one. The match tries both, and ignores case, blanks, `-` and `_`, as fontconfig compares families. CaskaydiaCove's files carry "CaskaydiaCove Nerd Font" and "CaskaydiaCove NF". So "caskaydiacove nf" finds them.
- **A console font by its kbd name.** On the command line, a name such as `ter-v16n` finds the console font of that name first (ADR-1200 D1). In Looks, typing a name searches the same list of ready fonts as scrolling.
- **A Nerd Fonts family and its variants.** Nerd Fonts builds each family in up to three variants: the plain one, Mono, and Propo, which carry "NF", "NFM" and "NFP" in their short names. Mono draws each icon in one cell, which suits a console's grid. The picker shows a Nerd Fonts family once, and picks its Mono variant when ready, then plain, then Propo (decision 6).
- **Two families of a similar name.** Cascadia Code NF is Microsoft's own build of Cascadia Code, with the Nerd Fonts icons. CaskaydiaCove Nerd Font is Nerd Fonts' build of the same design under another name. They are two families. When both are active, a search for "cascadia" lists both.
- **A name that matches no active family.** The picker points to Fonts, where the person can look for an inactive family. Suggestions in Looks come only from ready text fonts. The person confirms a choice with Enter.
- **A font is never called missing while a family of that name is installed.** A font that needs a system copy reads "user". A trusted system font that needs activation reads "system". When a set names a variant that is not installed, the problem names the variant and the family that is installed: "CaskaydiaCove Nerd Font Mono is not installed. CaskaydiaCove Nerd Font is." Its fix, `[f] Use CaskaydiaCove Nerd Font`, changes the look's font. "Not installed" is left for a font of which no file has the name.
- **What the font set records.** A set that vtium-config makes names the font by the family's full name, as the font gives it, whatever the person typed. A Nerd Fonts build gets a `check=` line with one of its icons, so the set tells it from the plain font (ADR-1204 D7).

On the command line, `vtium-config look set NAME --font FONT` searches all installed families. When the name matches no family, the command prints the closest names and changes nothing.

## What the person never sees in the common case

- **The active fonts list, in Save's review.** One line counts the activations, such as "4 font activations", and opens to list each file. The changes to the active fonts that follow from a look's font are part of that look's change.
- **The check's notes.** `vtium-config check`, `install` and Save print the problems and one summary line. `--verbose` prints every note, and `check --all` checks every font set on the machine.
- **Fonts that the person did not choose.** A look's font activates its own files and its layers' files only. When the person changes the look's font again, the activations that vtium-config made for the old font leave the draft with it (decision 5). A font that the person activated with Space, or that root activated, stays.
- **The font roles.** The card shows the set and text font together. The person can pick a family without editing individual roles.
- **The display group.** Use gives the look to the console's display group. The person reads the group's name in the line that names who uses the look, and in Save's review.

## What changes on the other family pages

- [Looks](looks.md) covers choosing a set or a text family, editing a role for one look or a shared set, and choosing a pointer theme under More details.
- [Fonts](fonts.md) covers activation and installation. The tasks that act on individual files and built-in fonts start in File types.
- [Installing and putting back](install-and-restore.md): Save's review lists changes in words, with a line for the activations.

## The friction the walk found

The steering session's notes number the walk's findings F1 to F14. Two findings share the number F5, so this list names them F5a and F5b.

| | What the walk found | What removes it |
|---|---|---|
| F1 | My-Look was used by no display group, so saving it changed nothing on the console, and no screen said so | The spine changes the look the console draws, which the Looks tab puts first. A look's card names who uses it, and `[Enter]` on Used by makes this look the console's look. `[u] Try it now` shows only on a vtium console. |
| F2 | The Looks tab said "1 font missing", the card said every font was active, and the check said the font was not installed | One function gives every font's state, and every screen and the check read it ([What vtium-config does](#what-vtium-config-does-behind-the-task)). |
| F3 | The person's "Cascadia Cove NF", the set's "CaskaydiaCove Nerd Font Mono", and the files' "CaskaydiaMono Nerd Font" and "Cascadia Code NF": nothing mapped them | [Font names](#font-names) |
| F4 | The Looks tab listed about 25 shipped font sets among the looks, with no guidance | The Looks tab groups font sets below the looks and names each look's set in the preview ([The screens](#the-screens)). |
| F5a | The top row read "17 not saved" on a draft whose vtium.conf equalled the installed file | The top row counts the changes the person made, and Save's review names them in words. |
| F5b | A look's Font set picker listed about 40 names, with no state, no sample and no hint of which held the font | The Text font line lists ready text fonts by name and previews the highlighted font (step 2). |
| F6 | The Fonts tab listed 3,163 fonts by file type, and a font's card offered no action | The Fonts tab groups families by feature and writing system in either order and offers `[u] Use in a look` for eligible text fonts. |
| F7 | A look's "Used by" could not be changed, and a look reached the console only through the Flow tab | `[Enter]` on a look's "Used by" line gives the look to the console's display group (every screen rule 4). |
| F8 | Save's trial needed k at the console, so a Save from tmux or ssh could not finish | After a confirmed Use, Save installs with no trial (every screen rule 5). Away from the console, Save installs with no trial, and the next login on a VT takes the change (decision 2). |
| F9 | A font the person never touched read "From: a change that Save has not installed yet" | A look's font activates its own files only, and a font's card names the look whose change activated it. |
| F10 | Save's review read "19 changes · 82 changes to the active fonts" for two changes to vtium.conf | Save's review lists the changes in words, and one line counts the activations. A pick activates four faces, not every file of a similar name. |
| F11 | The family CaskaydiaCove Nerd Font was installed, and the shipped set wanted its Mono variant, so the check called the font missing | The problem names the variant and the installed family, and offers `[f]` to use the family ([Font names](#font-names)). |
| F12 | `vtium-config check FILE` reported a font set that only the draft holds as missing | `check` on a draft, named by its path or not, counts the draft's font sets and activations, as Save's check does with `--with-frit` and `--with-active`. |
| F13 | `vtium-config install` printed about 30 lines of notes | Commands print the problems and one summary line, and `--verbose` prints the notes. |
| F14 | `apply` tried to install CaskaydiaCove's files from the home folder for everyone, because an earlier activation had pulled them into the draft. It then failed to start the development build's font helper. | A look's font activates its own files only, and the activations made for a font the look no longer uses leave the draft. The helper's failure comes from the development setup, which a card for `make vt-install` fixes apart from this page. |

## Decisions

The maintainer made decisions 1 to 11 on 2026-12-17 and decision 12 on 2026-12-18 while trying Looks on padnoir.

1. **Can the console try a font activated only in the draft?** Yes, when the system font passes the trust checks and root has not turned it off. The person presses k to keep the look for the session. Save installs the activation. A font still in the person's home folder needs Save first (every screen rule 4 and ADR-1205 D4).
2. **What does Save do when nobody can press k at the console?** ADR-1401 D12 runs a trial at every install onto a running vtium, and a Save from tmux or ssh times out (F8). Decision: when vtium-config does not run on a console of the running vtium, Save installs /etc/vtium with no trial and leaves the running sessions as they are. The next login on a VT takes the change, and Save's last line says so. The maintainer: "it should just work if the user logs out and in again on a vt"; an offer to install for the next login is defensive and goes.
3. **Does a pick reuse a font set that fits, or always make one?** Decision: reuse a set whose text font is the picked font and whose fonts are all installed, a catalog set included, and make one only when none fits. The set that vtium-config makes is a file like any other, so ADR-1204 D10 holds.
4. **Which files does a pick activate?** ADR-1205 D2 activates every trusted file of a family when the person activates the family on the Fonts tab. Decision: a pick activates Regular, Bold, Italic and Bold Italic, as the family has them, and the layers' files. Space on a family keeps ADR-1205 D2's whole family.
5. **Do the activations that a pick made leave when the look's font changes again?** Decision: yes, the activations that vtium-config made for a look in this draft leave with that font. Activations the person made with Space, and activations already installed, stay.
6. **Does the picker show a Nerd Fonts family once, and pick its Mono variant?** Yes. Mono comes first because its icons fit one cell. The picker takes the first ready variant in the order Mono, plain, Propo. Fonts offers a family for activation even when none of its variants is ready.
7. **How does the Fonts tab group families?** The [Fonts tab](fonts.md) opens with groups of families by feature. Enter on the header cycles through Family, Writing system, Family → Writing system, and Writing system → Family. All four views include families without printable ASCII, so the person can find and activate a family for any role. File types opens the tree by file type and class from ADR-1205 D2.
8. **Which fields stay on a look's card?** The first design kept Font, Size, Colors, and Effect beside Used by and the sample. The card now shows Font set and Text font together. The pointer theme stays under More details.
9. **Does the top row count the person's changes, not the lines that differ?** ADR-1403's status line counts the draft against the installed file, and its note of 2026-11-28 keeps that count in the top row. Decision: count each change as the person made it, one for each undo step. Save's review keeps the count of lines behind More.
10. **What does a change to a built-in look do?** Decision: the first change copies the look under a name of the person's own, such as `default-2`, and the message row names the copy. The console's display group then uses the copy once the person confirms Use.
11. **Does rule 20 reach the commands' output?** `vtium-config check`, `install` and `apply` print every note today. Decision: yes. A command prints its problems and one summary line, `--verbose` prints the rest, and ADR-1407's options table gains `--verbose`.
12. **Which fonts does Looks offer?** The maintainer said “the fonts menu item is where we manage fonts”. The Text font line on a look lists only text fonts that are ready to use. A font activated in the draft counts as active. The same rule applies when the person types a name. Installation and activation belong on the Fonts tab, as in ADR-1205 D1. This narrows the choices in Looks and leaves the commands unchanged.

## References

- [Rules on every screen](every-screen.md): rule 20, and rules 4, 5 and 9, which the spine relies on.
- [ADR-1205](https://github.com/vtium/vtium/blob/main/docs/architecture/font/ADR-1205-a-look-is-assembled-from-the-active-resources-and-a-resource-can-be-activated-only-from-a-root-owned-folder-on-a-filesystem-that-stays-mounted.md) D1, D2, D4, and D5 cover how the tabs divide the work, the Fonts tab's tree, the trust rule, and installing a font for everyone.
- [ADR-1204](https://github.com/vtium/vtium/blob/main/docs/architecture/font/ADR-1204-vtium-draws-its-own-messages-in-one-small-built-in-font-and-ships-a-catalog-of-font-sets-built-from-layers-with-terminus-working-out-of-the-box.md) D5, D6, D7 and D10: layers, roles, the `check=` line, and the font set made from one font.
- [ADR-1200](https://github.com/vtium/vtium/blob/main/docs/architecture/font/ADR-1200-glyphs-are-generated-at-run-time-in-a-sandboxed-helper-from-a-profile-s-frit.md) D1: how a `font:` source finds a family.
- [ADR-1401](https://github.com/vtium/vtium/blob/main/docs/architecture/platform/ADR-1401-heads-a-terminal-per-physical-display-placed-by-a-first-match-ruleset.md) D12: vtium's trial at an install.
- [ADR-1519](https://github.com/vtium/vtium/blob/main/docs/architecture/project/ADR-1519-vtium-config-s-interface-work-is-acceptance-test-driven-a-ui-spec-states-each-task-in-a-person-s-words-an-acceptance-test-case-encodes-it-and-fails-first-and-a-card-makes-it-pass.md) D2: the maintainer's approval before a task's case.
