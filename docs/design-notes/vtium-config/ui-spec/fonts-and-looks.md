# Fonts and looks

A person who wants a font on the console thinks of the font by its name. This page holds the task that starts from that name and ends with the console drawing the font. It also holds the rules that let the task cross vtium's layers without the person naming them. The [rules on every screen](every-screen.md) hold in each task, rule 20 above all.

The page is the steering session's draft of 2026-12-17, written after the maintainer and the steering session walked the task together in a shared terminal. It waits for the maintainer's approval (ADR-1519 D2), and its cards come after that approval. It names its hero shots as the other family pages do (ADR-1521 D10).

## The problem

On 2026-12-17 the maintainer tried vtium-config by hand, playing a person who wants the console in a font they know by name, Cascadia Code NF. The maintainer found it "both overwhelming and detailed and actually doesn't allow me to do what I want". In their words: "Think about what the user wants: just to define a font 'Cascadia Cove NF' and use it. Instead I'm being pushed around by the UI to install fonts, can't save for various reasons, a giant list of fonts in looks (what do I do with it?)."

Each card that built the TUI passed its cases, and each screen is right about its own layer. The TUI gives each of vtium's layers a screen of its own. The layers are the font file, the active fonts, the font set's roles, the look, the display group, and root's install with its trial. The person's task crosses all of them, and no screen speaks for the task. So the person carries the model in their head. The maintainer again: "we need enough to be informed, but every single detail is actually why we have a TUI — to make it easy to cover 80 percent."

## How do I switch my console to a font I name?

The person sits at the console, in vtium-config, and wants Cascadia Code NF at 14 pt.

1. **Find the look.** The person goes to the Looks tab. The look that the console draws comes first, marked "this console", and the highlight starts on it. Each look's line gives its font and size in words, such as "Terminus 16 pt". The person presses Enter, and the look's card opens.
2. **Pick the font by its name.** The person chooses Font and types "cascadia code nf". The picker lists the installed fonts whose names match, closest first. It draws a sample of the highlighted font beside the list, and gives each font's state in one word (see [Font names](#font-names)). The person picks Cascadia Code NF with Enter.
3. **Pick a size.** The person chooses Size. The list shows each size with the grid it gives on the console, such as "14 pt  120×40", as [the size task](looks.md#i-want-to-try-a-size-of-a-look-on-the-console) has it. The person picks 14 pt.
4. **Use it, and keep it.** The person presses u. The console draws the look at once, and vtium's banner counts down. The person presses k, so the console keeps the look until they log out (every screen rule 4).
5. **Save.** The person presses Ctrl+S. Save's review lists two changes in words, "The look My-Look uses Cascadia Code NF at 14 pt." and "Display group console uses My-Look.", and one line, "4 font activations". Ctrl+S confirms the review, and Save asks for root through sudo. The console already draws every change, so Save installs with no second banner (every screen rule 5).

vtium-config does the rest itself. When the person picks a font, vtium-config uses a font set that already holds that font, or makes one, as [What vtium-config does behind the task](#what-vtium-config-does-behind-the-task) says. It activates the font's files as part of the same change. Use gives the look to the console's display group, as rule 4 already says. The person never names a font set, a role, the active fonts or a display group.

When the console draws a built-in look, such as `default`, the first change copies it under a name of the person's own. The message row says so in one line. A built-in look stays as it is.

**When the font is not ready.** The picker's state word tells the person what the pick costs, before they pick:

| State | What it means | What the pick does |
|---|---|---|
| ready | installed for everyone and active | nothing more |
| not active | installed for everyone, and vtium does not draw it yet | the pick activates it, as part of the same change |
| in your home folder | installed for this user alone, so vtium may not draw it (ADR-1205 D4) | one question: "Install CaskaydiaCove Nerd Font for everyone when you save?" The person presses y. Use then offers Save first, because the font is not on the system yet, and Save's trial shows the font. |

The sentence in the last row says why in its own words: vtium draws only fonts that root installed. Decision 1 lets Use draw a font that is installed for everyone and trusted but not active yet, so a pick in the second row needs no Save first.

**From the command line.** `vtium-config look set My-Look --font "Cascadia Code NF" --size 14` makes the same change as steps 2 and 3, through the same code (every screen rule 9). `vtium-config look use My-Look` is step 4, and `vtium-config install` is step 5. The name `--font` is a draft for the card that adds it, beside today's `--frit`.

**Hero shot:** the console at 80×25 drawing Cascadia Code NF after Save. The look's card shows the font, the size and a sample, and the message row says that the configuration is saved.

No case covers this task yet. Its card adds `looks/switch-the-console-to-a-font-i-name.case`, and `looks/switch-the-console-to-a-font-from-the-command-line.case` for the commands. Each case names the other in its `see` line.

## What vtium-config does behind the task

Every layer stays, and vtium-config fills it in the person's place:

- **The font set.** When the person picks a font, vtium-config looks for a font set whose text font is that font and whose fonts are all installed. A catalog set, such as `caskaydia-cove`, or a set of the person's own can be one. When no set fits, vtium-config makes one named for the font, such as `cascadia-code-nf`. It adds the layers that ADR-1204 D6 gives a set: `nerd-symbols`, unless the font is a Nerd Fonts build, then `noto-emoji` and `unifont`, each where its fonts are installed. The set is a file like any other, so it says where every glyph comes from (ADR-1204 D10).
- **The active fonts.** The pick activates the files that the look draws: the font's Regular, Bold, Italic and Bold Italic, as the family has them, and the files of the set's layers. It activates nothing else. A font file that another font of a similar name installed stays as it was.
- **The display group.** Use gives the look to the console's display group, as one change that is not saved (every screen rule 4).
- **The state of each font.** One function in vtium-config-core gives a font's state, the one that ADR-1205 D4 describes under "Fonts a configuration uses but has not activated". The Looks tab, a look's card, the picker, the Fonts tab, Save's review and `vtium-config check` all read it, so no two screens disagree.

## The screens

Each screen shows enough to decide its step (every screen rule 20). The rest waits behind `[.] More`, the key that already opens the buttons the bar has no room for, or on the command line. Nothing is removed. More, Edit as text and the commands keep every detail (every screen rule 9).

| Screen | What it shows | What moves behind `[.] More` or to the command line |
|---|---|---|
| A look's card | the look's name; Font, as the font's name; Size, with the grid it gives; Colors; Effect; a sample in the look's font and colors; and one line naming the display groups that use the look. `[Enter]` on Used by makes this look the console's look in the draft, and Save installs it. `[u] Try it now` tries the look on the console, and shows only on a vtium console. A look that no display group uses says so on that line. | the font set's name and its roles and layers, the pointer theme, the minimum cell, the engine, hinting, line spacing and the other keys of `look set` |
| The Looks tab | the looks, with the console's look first and marked "this console". Each line names the look's font and size. The preview beside the list draws a sample and names the display groups that use the look. | the font sets and the pointer themes, in a closed section "Font sets and pointer themes" at the end of the list; New font set and the font set's form |
| The font picker | a search line, the fonts whose names match with the closest first, each font's state in one word, and a sample of the highlighted font | the font sets that hold the font; other variants of a Nerd Fonts family (decision 6); fonts that cannot fill the text role, such as symbol and emoji fonts |
| The Fonts tab | the fonts that can fill a look's text role, which hold every printable ASCII character, with the monospaced fonts first. One line for each family, with its state in one word, and a sample of the highlighted family. | ADR-1205 D2's tree by file type and class, the symbol and emoji fonts, activation counts, and the trust marks' details, as choices of the tab's Show filter |
| A font's card | a sample, the styles the family has, its state in one sentence, the looks that use it, and `[u] Use in a look`, which sets the font of the console's look unless the person picks another look | each file of the family with its path, its size and its trust check; Activate and Deactivate for a single style; Install for everyone |
| The top row | the draft's name, one count of the changes the person made, and the count of problems | the count of lines that differ from the installed files, which Save's review gives under More |
| Save's review | each change in the person's words, one line each, such as "The look My-Look uses Cascadia Code NF at 14 pt."; one line for the activations, "4 font activations"; one line for the files Save installs, "1 font set"; the problems, one sentence each; and the command that Save runs under sudo | the activations, one by one, and the files Save installs, each with its path: the line that counts them opens to list them. The changes as lines of vtium.conf and of the active fonts list. |
| The check on the command line | each problem on a line of its own, with what fixes it, and one summary line, such as "vtium.conf: 1 problem."; and each key vtium does not read, without `--verbose`, naming the key it likely meant, such as "sorce is not a key vtium reads; did you mean source?" | the notes and the warnings that need no action, under `--verbose`, and the check of every font set on the machine, under `check --all` |
| A problem, in the TUI | one sentence in the person's words, such as "My-Look uses CaskaydiaCove Nerd Font Mono, which is not installed.", and the key that fixes it, such as `[f] Use CaskaydiaCove Nerd Font` | the file, line and key the problem comes from, and the check's own words |
| A question | the question in one sentence, and its choices | why vtium-config asks, in a sentence the person opens with `[?] Why` |

The steering session's proposal moved Effect behind More, as it moved the pointer theme. This draft keeps Effect on the card, because [Effects](effects.md) gives it six tasks of its own (decision 8). It also adds the top row and a question, which the walk met too.

## Font names

A person types a font's name the way they know it, and a font file carries more than one name. vtium-config resolves the name through the same match that vtium's font helper uses, `names::matches` in `crates/vtium-font-helper/src/names.rs`. So whatever vtium-config resolves, vtium draws.

- **Every name a file carries.** A font file's family has a full name and, often, a short one. The match tries both, and ignores case, blanks, `-` and `_`, as fontconfig compares families. CaskaydiaCove's files carry "CaskaydiaCove Nerd Font" and "CaskaydiaCove NF". So "caskaydiacove nf" finds them.
- **A console font by its kbd name.** A name such as `ter-v16n` finds the console font of that name first, as a `font:` source does (ADR-1200 D1).
- **A Nerd Fonts family and its variants.** Nerd Fonts builds each family in up to three variants: the plain one, Mono, and Propo, which carry "NF", "NFM" and "NFP" in their short names. Mono draws each icon in one cell, which suits a console's grid. The picker shows a Nerd Fonts family once, and picks its Mono variant where it is installed (decision 6).
- **Two families of a similar name.** Cascadia Code NF is Microsoft's own build of Cascadia Code, with the Nerd Fonts icons. CaskaydiaCove Nerd Font is Nerd Fonts' build of the same design under another name. They are two families, so a search for "cascadia" lists both, each with its sample.
- **A name that matches no family.** The picker says "No installed font is named Cascadia Cove NF.", and lists the installed families whose names are closest, by spelling, with their samples. For "Cascadia Cove NF" these are CaskaydiaCove Nerd Font and Cascadia Code NF. The person picks one, or none. vtium-config never picks for them, apart from the one case where the name matches a single family exactly.
- **A font is never called missing while a family of that name is installed.** A font in the person's home folder reads "in your home folder", with Install for everyone. A font installed for everyone and not active reads "not active". When a set names a variant that is not installed, the problem names the variant and the family that is installed: "CaskaydiaCove Nerd Font Mono is not installed. CaskaydiaCove Nerd Font is." Its fix, `[f] Use CaskaydiaCove Nerd Font`, changes the look's font. "Not installed" is left for a font of which no file has the name.
- **What the font set records.** A set that vtium-config makes names the font by the family's full name, as the font gives it, whatever the person typed. A Nerd Fonts build gets a `check=` line with one of its icons, so the set tells it from the plain font (ADR-1204 D7).

On the command line, `vtium-config look set NAME --font FONT` resolves FONT in the same way. When the name matches no family, the command prints the closest names and changes nothing.

## What the person never sees in the common case

- **The active fonts list, in Save's review.** One line counts the activations, such as "4 font activations", and opens to list each file. The changes to the active fonts that follow from a look's font are part of that look's change.
- **The check's notes.** `vtium-config check`, `install` and Save print the problems and one summary line. `--verbose` prints every note, and `check --all` checks every font set on the machine.
- **Fonts that the person did not choose.** A look's font activates its own files and its layers' files only. When the person changes the look's font again, the activations that vtium-config made for the old font leave the draft with it (decision 5). A font that the person activated with Space, or that root activated, stays.
- **The font set and its roles.** The look's card names the font. The font set that holds it, and its layers, wait behind More.
- **The display group.** Use gives the look to the console's display group. The person reads the group's name in the line that names who uses the look, and in Save's review.

## What changes on the other family pages

The cards for this page rewrite these tasks once the maintainer approves the page. No family page changes in this page's commit.

- [Looks](looks.md): "How do I change the font set of a look?" becomes a change of the look's font, and the font set moves behind More. "How do I check a look's font set?" reads the font in the list's line. "How do I make a font set from a font for each role?" and "How do I change the fonts of a font set?" start from the closed section at the end of the Looks tab. "How do I give each look its own pointer theme?" opens More on the card first.
- [Fonts](fonts.md): "How do I activate a font file and install only that change?" and "Can the built-in font be turned off?" start from the filter by file type, since the Fonts tab opens on the fonts that can draw text. "How do I install a font file that the machine does not have yet?" also starts from the picker, with its one question.
- [Installing and putting back](install-and-restore.md): Save's review lists changes in words, with a line for the activations.

## The friction the walk found

The steering session's notes number the walk's findings F1 to F14. Two findings share the number F5, so this list names them F5a and F5b.

| | What the walk found | What removes it |
|---|---|---|
| F1 | My-Look was used by no display group, so saving it changed nothing on the console, and no screen said so | The spine changes the look the console draws, which the Looks tab puts first. A look's card names who uses it, and `[Enter]` on Used by makes this look the console's look. `[u] Try it now` shows only on a vtium console. |
| F2 | The Looks tab said "1 font missing", the card said every font was active, and the check said the font was not installed | One function gives every font's state, and every screen and the check read it ([What vtium-config does](#what-vtium-config-does-behind-the-task)). |
| F3 | The person's "Cascadia Cove NF", the set's "CaskaydiaCove Nerd Font Mono", and the files' "CaskaydiaMono Nerd Font" and "Cascadia Code NF": nothing mapped them | [Font names](#font-names) |
| F4 | The Looks tab listed about 25 shipped font sets among the looks, with no guidance | The Looks tab lists looks, and the font sets wait in a closed section at its end ([The screens](#the-screens)). |
| F5a | The top row read "17 not saved" on a draft whose vtium.conf equalled the installed file | The top row counts the changes the person made, and Save's review names them in words. |
| F5b | A look's Font set picker listed about 40 names, with no state, no sample and no hint of which held the font | The card's Font line picks a font by its name, with a sample and a state (step 2). |
| F6 | The Fonts tab listed 3,163 fonts by file type, and a font's card offered no action | The Fonts tab opens on the fonts that can draw text, and a font's card offers `[u] Use in a look`. |
| F7 | A look's "Used by" could not be changed, and a look reached the console only through the Flow tab | `[Enter]` on a look's "Used by" line gives the look to the console's display group (every screen rule 4). |
| F8 | Save's trial needed k at the console, so a Save from tmux or ssh could not finish | After a confirmed Use, Save installs with no trial (every screen rule 5). Away from the console, Save installs with no trial, and the next login on a VT takes the change (decision 2). |
| F9 | A font the person never touched read "From: a change that Save has not installed yet" | A look's font activates its own files only, and a font's card names the look whose change activated it. |
| F10 | Save's review read "19 changes · 82 changes to the active fonts" for two changes to vtium.conf | Save's review lists the changes in words, and one line counts the activations. A pick activates four faces, not every file of a similar name. |
| F11 | The family CaskaydiaCove Nerd Font was installed, and the shipped set wanted its Mono variant, so the check called the font missing | The problem names the variant and the installed family, and offers `[f]` to use the family ([Font names](#font-names)). |
| F12 | `vtium-config check FILE` reported a font set that only the draft holds as missing | `check` on a draft, named by its path or not, counts the draft's font sets and activations, as Save's check does with `--with-frit` and `--with-active`. |
| F13 | `vtium-config install` printed about 30 lines of notes | Commands print the problems and one summary line, and `--verbose` prints the notes. |
| F14 | `apply` tried to install CaskaydiaCove's files from the home folder for everyone, because an earlier activation had pulled them into the draft. It then failed to start the development build's font helper. | A look's font activates its own files only, and the activations made for a font the look no longer uses leave the draft. The helper's failure comes from the development setup, which a card for `make vt-install` fixes apart from this page. |

## Decisions

The maintainer took each of the steering session's leans on 2026-12-17, and refined the second. Each decision names the record it changes.

1. **Can Use draw a font that is installed for everyone but not active yet?** Today Use draws only active fonts, so the spine's Use offers Save first for most fonts the person names (every screen rule 4, "What Use draws", and ADR-1205 D4). Decision: yes. The font sits in a root-owned folder and passes every other check of the trust rule, and the trial lasts only when the person presses k at the machine. The activation then installs with Save. Without it, a pick of a font that is not active turns Use into one action, "Save and try", whose trial is the Use.
2. **What does Save do when nobody can press k at the console?** ADR-1401 D12 runs a trial at every install onto a running vtium, and a Save from tmux or ssh times out (F8). Decision: when vtium-config does not run on a console of the running vtium, Save installs /etc/vtium with no trial and leaves the running sessions as they are. The next login on a VT takes the change, and Save's last line says so. The maintainer: "it should just work if the user logs out and in again on a vt"; an offer to install for the next login is defensive and goes.
3. **Does a pick reuse a font set that fits, or always make one?** Decision: reuse a set whose text font is the picked font and whose fonts are all installed, a catalog set included, and make one only when none fits. The set that vtium-config makes is a file like any other, so ADR-1204 D10 holds.
4. **Which files does a pick activate?** ADR-1205 D2 activates every trusted file of a family when the person activates the family on the Fonts tab. Decision: a pick activates Regular, Bold, Italic and Bold Italic, as the family has them, and the layers' files. Space on a family keeps ADR-1205 D2's whole family.
5. **Do the activations that a pick made leave when the look's font changes again?** Decision: yes, the activations that vtium-config made for a look in this draft leave with that font. Activations the person made with Space, and activations already installed, stay.
6. **Does the picker show a Nerd Fonts family once, and pick its Mono variant?** Decision: yes, where the Mono variant is installed, because its icons fit one cell. The plain and Propo variants wait behind More.
7. **Does the Fonts tab open on the fonts that can draw text?** ADR-1205 D2, its note of 2026-11-28, lists the fonts as a tree by file type and class. Decision: yes, and the tree stays as a filter. ADR-1201 D3's views table changes with it.
8. **Which fields stay on a look's card?** Decision: Font, Size, Colors and Effect, with the sample and the "Used by" line. The pointer theme and the font set move behind More, so the pointer theme's task in [Looks](looks.md) gains a step.
9. **Does the top row count the person's changes, not the lines that differ?** ADR-1403's status line counts the draft against the installed file, and its note of 2026-11-28 keeps that count in the top row. Decision: count each change as the person made it, one for each undo step. Save's review keeps the count of lines behind More.
10. **What does a change to a built-in look do?** Decision: the first change copies the look under a name of the person's own, such as `default-2`, and the message row names the copy. The console's display group then uses the copy once the person confirms Use.
11. **Does rule 20 reach the commands' output?** `vtium-config check`, `install` and `apply` print every note today. Decision: yes. A command prints its problems and one summary line, `--verbose` prints the rest, and ADR-1407's options table gains `--verbose`.

## References

- [Rules on every screen](every-screen.md): rule 20, and rules 4, 5 and 9, which the spine relies on.
- [ADR-1205](../../../architecture/font/ADR-1205-a-look-is-assembled-from-the-active-resources-and-a-resource-can-be-activated-only-from-a-root-owned-folder-on-a-filesystem-that-stays-mounted.md) D2, D4 and D5: the Fonts tab's tree, the trust rule, the five states of a font, and installing a font for everyone.
- [ADR-1204](../../../architecture/font/ADR-1204-vtium-draws-its-own-messages-in-one-small-built-in-font-and-ships-a-catalog-of-font-sets-built-from-layers-with-terminus-working-out-of-the-box.md) D5, D6, D7 and D10: layers, roles, the `check=` line, and the font set made from one font.
- [ADR-1200](../../../architecture/font/ADR-1200-glyphs-are-generated-at-run-time-in-a-sandboxed-helper-from-a-profile-s-frit.md) D1: how a `font:` source finds a family.
- [ADR-1401](../../../architecture/platform/ADR-1401-heads-a-terminal-per-physical-display-placed-by-a-first-match-ruleset.md) D12: vtium's trial at an install.
- [ADR-1519](../../../architecture/project/ADR-1519-vtium-config-s-interface-work-is-acceptance-test-driven-a-ui-spec-states-each-task-in-a-person-s-words-an-acceptance-test-case-encodes-it-and-fails-first-and-a-card-makes-it-pass.md) D2: the maintainer's approval before a task's case.
