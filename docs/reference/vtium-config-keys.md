<!-- Generated from ADR-1403's interface tree and key table by the test the_keys_page_matches_the_tables in crates/vtium-config-widgets/tests/keys_page.rs. VTIUM_CONFIG_BLESS=1 cargo test -p vtium-config-widgets --test keys_page rewrites it. -->

# vtium-config's screens and keys

vtium-config's TUI is its full-screen view of the configuration, which `vtium config tui` opens. This page lists every screen of the TUI and what each key does there. The TUI's Help tab and its action bar come from the same two tables as this page, so they say the same. [Configure vtium](../configure.md#the-tui) explains what the TUI is for.

The diagram shows how the screens open from one another. A dashed box is a screen that is not built as described yet. Its section links the issue that tracks it, and says what vtium-config has today.

```mermaid
flowchart LR
    tui["tui"]
    flow["flow"]
    flow_detail["flow.detail"]
    flow_detail_typing["flow.detail.typing"]
    flow_detail_choices["flow.detail.choices"]
    flow_info["flow.info"]
    flow_card["flow.card"]
    flow_card_list["flow.card.list"]
    flow_card_typing["flow.card.typing"]
    flow_new_card["flow.new-card"]
    flow_maker["flow.maker"]
    flow_maker_picker["flow.maker.picker"]
    flow_maker_picker_typing["flow.maker.picker.typing"]
    flow_others["flow.others"]
    flow_policy["flow.policy"]
    looks["looks"]
    looks_resources["looks-resources"]
    looks_look["looks.look"]
    looks_look_list["looks.look.list"]
    looks_look_typing["looks.look.typing"]
    looks_font_set["looks.font-set"]
    looks_palette["looks.palette"]
    looks_pointer["looks.pointer"]
    looks_scheme_name["looks.scheme-name"]
    looks_scheme_edit["looks.scheme-edit"]
    looks_scheme_edit_list["looks.scheme-edit.list"]
    looks_scheme_edit_typing["looks.scheme-edit.typing"]
    looks_new_frit["looks.new-frit"]
    looks_new_frit_typing["looks.new-frit.typing"]
    looks_new_frit_list["looks.new-frit.list"]
    looks_font_set_name["looks.font-set-name"]
    fonts["fonts"]
    fonts_filter["fonts.filter"]
    fonts_add_to_set["fonts.add-to-set"]
    fonts_font["fonts.font"]
    fonts_card["fonts.card"]
    fonts_card_looks["fonts.card.looks"]
    effects["effects"]
    effects_filter["effects.filter"]
    effects_effect["effects.effect"]
    settings["settings"]
    settings_section["settings.section"]
    settings_section_typing["settings.section.typing"]
    settings_section_list["settings.section.list"]
    help["help"]
    any["any"]
    any_question_confirm["any.question.confirm"]
    any_question_deactivate["any.question.deactivate"]
    any_question_system_font["any.question.system-font"]
    any_question_missing_font["any.question.missing-font"]
    any_question_window_ops["any.question.window-ops"]
    any_question_quit["any.question.quit"]
    any_question_anyway["any.question.anyway"]
    any_problems_anyway["any.problems.anyway"]
    any_use["any.use"]
    any_too_small["any.too-small"]
    any_about["any.about"]
    any_search["any.search"]
    any_search_list["any.search.list"]
    any_filter["any.filter"]
    any_find["any.find"]
    any_menu_file_manage["any.menu.file.manage"]
    any_menu_file_manage_typing["any.menu.file.manage.typing"]
    any_history_version["any.history.version"]
    any_history_view["any.history.view"]
    any_menu_file["any.menu.file"]
    any_menu_file_open["any.menu.file.open"]
    any_menu_file_history["any.menu.file.history"]
    any_menu_actions["any.menu.actions"]
    any_problems["any.problems"]
    any_save["any.save"]
    any_save_restart["any.save.restart"]
    any_save_done["any.save.done"]
    any_save_trial["any.save.trial"]
    any_changes["any.changes"]
    any_editor["any.editor"]
    any_new["any.new"]
    tui --> flow
    flow --> flow_detail
    flow_detail --> flow_detail_typing
    flow_detail --> flow_detail_choices
    flow --> flow_info
    flow --> flow_card
    flow_card --> flow_card_list
    flow_card --> flow_card_typing
    flow --> flow_new_card
    flow --> flow_maker
    flow_maker --> flow_maker_picker
    flow_maker_picker --> flow_maker_picker_typing
    flow --> flow_others
    flow --> flow_policy
    tui --> looks
    looks --> looks_resources
    looks --> looks_look
    looks_look --> looks_look_list
    looks_look --> looks_look_typing
    looks --> looks_font_set
    looks_resources --> looks_palette
    looks_resources --> looks_pointer
    looks_resources --> looks_scheme_name
    looks_resources --> looks_scheme_edit
    looks_scheme_edit --> looks_scheme_edit_list
    looks_scheme_edit --> looks_scheme_edit_typing
    looks --> looks_new_frit
    looks_new_frit --> looks_new_frit_typing
    looks_new_frit --> looks_new_frit_list
    looks --> looks_font_set_name
    tui --> fonts
    fonts --> fonts_filter
    fonts --> fonts_add_to_set
    fonts --> fonts_font
    fonts --> fonts_card
    fonts_card --> fonts_card_looks
    tui --> effects
    effects --> effects_filter
    effects --> effects_effect
    tui --> settings
    settings --> settings_section
    settings_section --> settings_section_typing
    settings_section --> settings_section_list
    tui --> help
    tui --> any
    any --> any_question_confirm
    any --> any_question_deactivate
    any --> any_question_system_font
    any --> any_question_missing_font
    any --> any_question_window_ops
    any --> any_question_quit
    any --> any_question_anyway
    any_question_anyway --> any_problems_anyway
    any --> any_use
    any --> any_too_small
    any --> any_about
    any --> any_search
    any --> any_search_list
    any --> any_filter
    any --> any_find
    any_menu_file_open --> any_menu_file_manage
    any_menu_file_manage --> any_menu_file_manage_typing
    any_menu_file_history --> any_history_version
    any_history_version --> any_history_view
    any --> any_menu_file
    any_menu_file --> any_menu_file_open
    any_menu_file --> any_menu_file_history
    any --> any_menu_actions
    any --> any_problems
    any --> any_save
    any_save --> any_save_restart
    any_save --> any_save_done
    any_save --> any_save_trial
    any --> any_changes
    any --> any_editor
    any --> any_new
```

Each section below names a screen by its place in the tree, says how you open and leave it, and lists its keys. The column "Shown as" gives the word the TUI shows beside the key, on the action bar or in the Help tab. A dash marks a key that neither of them shows.

## `tui`

Vtium-config's TUI, run at a terminal of at least 80×25.

**Open it:** Vtium config with no command, at a terminal.

**Leave it:** Q quits or asks; Ctrl-C quits, and the draft keeps every change.

| Key | Shown as | What it does |
|---|---|---|
| Help and key line | - | Show, for the place you are in, the keys that act there and what each does. |

## `flow`

The Flow tab: CONFIGURATION, NEW ROUTE and PARTS.

**Open it:** The TUI opens here; Tab from the tab before it, Shift-Tab from the tab after it, in the views table's order.

**Leave it:** Tab to the next tab, Shift-Tab to the tab before, in the views table's order.

| Key | Shown as | What it does |
|---|---|---|
| Space | pick | Picks the highlighted part into NEW ROUTE, or takes it out. On a display that vtium cannot identify, asks whether to pick All displays in its place, and [y] picks All displays. |
| Enter | open | Opens the highlighted box: a part's detail, a route's card, a template's part maker, or the list of other inputs. |
| a | add route | Adds the route in NEW ROUTE to the configuration. |
| e | revise | Takes the highlighted route out of the configuration into NEW ROUTE, to change it. On a box that is not a route, says how to choose a route. |
| Esc | clear | Clears NEW ROUTE. If NEW ROUTE holds a route that you took out to revise, the route leaves the configuration. While NEW ROUTE is empty, says that there is nothing to clear. |
| Ctrl-S | Save | Opens Save's review of what Save changes in /etc/vtium/vtium.conf. [Ctrl+S] there saves. |
| Ctrl-R | - | Opens History from any screen but History's own, in File's menu: the snapshots of /etc/vtium/vtium.conf that saves replaced, newest first. [Esc] closes the list and the menu. |
| Ctrl-Z | Undo | Undoes the last change and identifies it, or reports that there is nothing to undo. |
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Tab | next tab | Moves to the next tab. |
| Shift-Tab | tab before | Moves to the tab before. |
| 1 | go to tab | Opens the Fonts tab. |
| 2 | go to tab | Opens the Effects tab. |
| 3 | go to tab | Opens the Looks tab. |
| 5 | go to tab | Opens the Settings tab. |
| 6 | go to tab | Opens the Help tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| action bar | - | Shows a button for each action here, its key in brackets. Where the buttons do not fit, the bar leaves out the lowest first, and ends with [.] More. |
| . | More | Opens a menu of actions that do not fit on the action bar. Unavailable when all actions fit. |
| Up | move | Moves to the box above. |
| Down | move | Moves to the box below. |
| Left | move | Moves to the previous box, continuing on the previous line. |
| Right | move | Moves to the next box, continuing on the next line. |
| Home | first | Goes to the first box. |
| End | last | Goes to the last box. |
| PgUp | scroll | Scrolls up by a window. |
| PgDn | scroll | Scrolls down by a window. |
| d | read devices again | Reads the connected displays and input devices again. |
| p | live trial | Runs a live trial of the complete route in NEW ROUTE on the console for 10 seconds. Then vtium goes back. [k] pressed there keeps the route, as [a] adds it. In another terminal, says that a live trial needs a vtium console. |
| Delete | remove route | Asks whether to remove the route of the highlighted display group, and names the displays and input devices that then lose their terminal. [y] removes the display group and its rules, as one change. On a box that is not a route, says how to choose a route. |
| c | policy | Shows the policies in a list box under CONFIGURATION's heading. The policy says what vtium does with an input device that no rule names. [Enter] sets the highlighted policy, as one change. |
| Click on a tab's name | - | Goes to that tab. |
| Click on a box | - | Highlights the box. A click on a display or an input device in PARTS also picks it into NEW ROUTE, or takes it out, as [Space] does. A second click on another highlighted box opens it. |
| Wheel up | - | Moves to the box above, as [Up] does. |
| Wheel down | - | Moves to the box below, as [Down] does. |
| Alt-F | File | Opens the File menu for managing configuration files. |
| Alt-A | Actions | Opens the Actions menu, which holds what acts at once on this machine or on the console. |
| Alt-N, Alt-E, Alt-L, Alt-O, Alt-S, Alt-H | go to tab | Opens the tab whose letter is underlined: Fonts, Effects, Looks, Flow, Settings or Help. |
| F10 | Menu | Opens the menu bar on the File menu. |
| Click on a menu's name | - | Opens that menu. |
| Click on a button of the action bar | - | Does what the button's key does. |
| Alt-P | Problems | Opens the Problems screen, as File › Problems does: every problem the check finds, with its place and its whole text. |
| Click on the top row's counts | - | A click on the problems count opens the Problems screen, and a click on the count not saved opens Show changes. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it, or reports that there is nothing to redo. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |
| Ctrl-F, ? | Find | Opens Find in the search row: what matches in every tab, listed above it. This screen offers no search of its own. |

## `flow.detail`

A part's detail on its label line: the part's name and label, with the choices that narrow it below.

**Open it:** Enter on a display or an input in PARTS; Up from the first choice.

**Leave it:** Esc to flow; Down, End and PgDn to flow.detail.choices; Enter to flow.detail.typing.

| Key | Shown as | What it does |
|---|---|---|
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Esc | back | Returns to the highlighted part. Each change goes into the draft as soon as you make it. |
| Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Shift-Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| action bar | - | Shows a button for each action here, its key in brackets. Where the buttons do not fit, the bar leaves out the lowest first, and ends with [.] More. |
| . | More | Opens a menu of actions that do not fit on the action bar. Unavailable when all actions fit. |
| Up | - | Does nothing on the label line, which is the first line of the detail. |
| Down | choices | Moves from the label line to the part's first choice. |
| End | choices | Moves from the label line to the last choice. |
| PgDn | choices | Moves from the label line down by a page of choices. |
| Enter | label | Lets you type the part's label. |
| Click | - | Unavailable until you press [Esc] to close the current view. |
| Wheel up | - | Acts as [Up] does in what is open. |
| Wheel down | - | Acts as [Down] does in what is open. |
| Ctrl-Z | Undo | Undoes the last change and identifies it without closing the current view. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it without closing the current view. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |
| Ctrl-F, ? | Find | Opens Find above what is open here, which offers no search of its own. [Esc] from Find comes back here, and [Enter] on a match closes what is open and goes to the item. |
| Ctrl-S | - | Opens Save's review, as [Ctrl+S] on a tab does. What is open here stays open, and [Esc] in the review comes back to it. |
| Alt-F | - | Opens the File menu over what is open here. |
| Alt-A | - | Opens the Actions menu over what is open here. |
| Alt-N, Alt-E, Alt-L, Alt-O, Alt-S, Alt-H | - | Opens the tab whose letter is underlined: Fonts, Effects, Looks, Flow, Settings or Help. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Alt-P | - | Opens the Problems screen over what is open here, as File › Problems does. |
| Click on a menu's name | - | Opens that menu over what is open here. |
| Click on a tab's name | - | Goes to that tab. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Click on the top row's counts | - | A click on the problems count opens the Problems screen over what is open here. A click on the count not saved opens Show changes there. |

## `flow.detail.typing`

A part's label being typed.

**Open it:** Enter on the detail's label line.

**Leave it:** Enter keeps it and Esc drops it, both to flow.detail.

| Key | Shown as | What it does |
|---|---|---|
| q | - | Types the letter q. |
| Esc | cancel | Discards the text you entered and goes back. |
| Tab | - | Unavailable while typing. |
| Shift-Tab | - | Unavailable while typing. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| Enter | keep | Keeps the value you typed. |
| Backspace | delete | Deletes the character before the cursor. |
| any letter | type | Types the letter. |
| Click | - | Unavailable while typing. |
| Wheel up, Wheel down | - | Unavailable while typing. |
| Ctrl-Z | - | Unavailable while typing. Press [Esc] to discard the text you entered. |
| Ctrl-Y | - | Unavailable while typing. |
| F1 | - | Unavailable while typing. |
| Ctrl-F | - | Unavailable while you type a value, or in Find. |

## `flow.detail.choices`

A part's narrowing choices: the narrower parts the part's detail offers to pick into NEW ROUTE.

**Open it:** Down from the label line of a part's detail; Enter on a display or an input in NEW ROUTE, which opens on the part's own choice.

**Leave it:** Up from the first choice, Home, and PgUp near the top go to flow.detail; Enter picks a choice and goes to flow; Esc goes to flow.

| Key | Shown as | What it does |
|---|---|---|
| Up | move | Moves to the choice above, and from the first choice back to the label line. |
| Down | move | Moves to the choice below. |
| Home | top | Goes to the label line at the top of the detail. |
| End | last | Goes to the last choice. |
| PgUp | page up | Moves up by a page, as far as the label line. |
| PgDn | page down | Moves down by a page. |
| Enter | pick | Picks the part narrowed to the highlighted choice into NEW ROUTE, and closes the detail. |
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Esc | back | Goes back, with the same item highlighted. |
| Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Shift-Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| Wheel up | - | Acts as [Up] does in what is open. |
| Wheel down | - | Acts as [Down] does in what is open. |
| Click | - | Unavailable until you press [Esc] to close the current view. |
| action bar | - | Shows a button for each action here, its key in brackets. Where the buttons do not fit, the bar leaves out the lowest first, and ends with [.] More. |
| . | More | Opens a menu of actions that do not fit on the action bar. Unavailable when all actions fit. |
| Ctrl-Z | Undo | Undoes the last change and identifies it without closing the current view. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it without closing the current view. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |
| Ctrl-F, ? | Find | Opens Find above what is open here, which offers no search of its own. [Esc] from Find comes back here, and [Enter] on a match closes what is open and goes to the item. |
| Ctrl-S | - | Opens Save's review, as [Ctrl+S] on a tab does. What is open here stays open, and [Esc] in the review comes back to it. |
| Alt-F | - | Opens the File menu over what is open here. |
| Alt-A | - | Opens the Actions menu over what is open here. |
| Alt-N, Alt-E, Alt-L, Alt-O, Alt-S, Alt-H | - | Opens the tab whose letter is underlined: Fonts, Effects, Looks, Flow, Settings or Help. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Alt-P | - | Opens the Problems screen over what is open here, as File › Problems does. |
| Click on a menu's name | - | Opens that menu over what is open here. |
| Click on a tab's name | - | Goes to that tab. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Click on the top row's counts | - | A click on the problems count opens the Problems screen over what is open here. A click on the count not saved opens Show changes there. |

## `flow.info`

The detail of a display or an input of a path in CONFIGURATION, of the roaming inputs, or of Nowhere: what it matches and where it goes, read-only.

**Open it:** Enter on a display or an input of a path in CONFIGURATION, of the roaming inputs, or of Nowhere.

**Leave it:** Esc to flow; e takes the path into NEW ROUTE and goes to flow.

| Key | Shown as | What it does |
|---|---|---|
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Esc | back | Goes back, with the same item highlighted. |
| Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Shift-Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| action bar | - | Shows a button for each action here, its key in brackets. Where the buttons do not fit, the bar leaves out the lowest first, and ends with [.] More. |
| . | More | Opens a menu of actions that do not fit on the action bar. Unavailable when all actions fit. |
| e | revise | Takes this route out of the configuration into NEW ROUTE, to change it. While NEW ROUTE holds another route, [e] says so and changes nothing. |
| Click | - | Unavailable until you press [Esc] to close the current view. |
| Wheel up | - | Acts as [Up] does in what is open. |
| Wheel down | - | Acts as [Down] does in what is open. |
| Ctrl-Z | Undo | Undoes the last change and identifies it without closing the current view. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it without closing the current view. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |
| Ctrl-F, ? | Find | Opens Find above what is open here, which offers no search of its own. [Esc] from Find comes back here, and [Enter] on a match closes what is open and goes to the item. |
| Ctrl-S | - | Opens Save's review, as [Ctrl+S] on a tab does. What is open here stays open, and [Esc] in the review comes back to it. |
| Alt-F | - | Opens the File menu over what is open here. |
| Alt-A | - | Opens the Actions menu over what is open here. |
| Alt-N, Alt-E, Alt-L, Alt-O, Alt-S, Alt-H | - | Opens the tab whose letter is underlined: Fonts, Effects, Looks, Flow, Settings or Help. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Alt-P | - | Opens the Problems screen over what is open here, as File › Problems does. |
| Click on a menu's name | - | Opens that menu over what is open here. |
| Click on a tab's name | - | Goes to that tab. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Click on the top row's counts | - | A click on the problems count opens the Problems screen over what is open here. A click on the count not saved opens Show changes there. |

## `flow.card`

An added path's terminal card, in CONFIGURATION.

**Open it:** Enter on the terminal box of a path in CONFIGURATION.

**Leave it:** Esc to flow; e revises the path and goes to flow.

| Key | Shown as | What it does |
|---|---|---|
| Left | choose | Steps the highlighted field to its choice before. |
| Right | choose | Steps the highlighted field to its next choice. |
| Enter | set | Sets the highlighted field to the choice under the cursor. Where that choice is typed, lets you type a value, such as the new display group's name or a login command. |
| e | revise this route | Moves this route from the configuration to NEW ROUTE for editing. |
| Esc | back | Returns to the highlighted display group. Each change goes into the draft as soon as you make it. |
| Ctrl-Z | Undo | Undoes the last change and identifies it without closing the current view. |
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Shift-Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| Enter | - | On the card's look, shows the looks to choose from as a list box under the line: the default look first, then the draft's looks. |
| action bar | - | Shows a button for each action here, its key in brackets. Where the buttons do not fit, the bar leaves out the lowest first, and ends with [.] More. |
| . | More | Opens a menu of actions that do not fit on the action bar. Unavailable when all actions fit. |
| Up | move | Moves to the field above. |
| Down | move | Moves to the field below. |
| Click | - | Unavailable until you press [Esc] to close the current view. |
| Wheel up | - | Acts as [Up] does in what is open. |
| Wheel down | - | Acts as [Down] does in what is open. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it without closing the current view. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |
| Ctrl-F, ? | Find | Opens Find above what is open here, which offers no search of its own. [Esc] from Find comes back here, and [Enter] on a match closes what is open and goes to the item. |
| Ctrl-S | - | Opens Save's review, as [Ctrl+S] on a tab does. What is open here stays open, and [Esc] in the review comes back to it. |
| Alt-F | - | Opens the File menu over what is open here. |
| Alt-A | - | Opens the Actions menu over what is open here. |
| Alt-N, Alt-E, Alt-L, Alt-O, Alt-S, Alt-H | - | Opens the tab whose letter is underlined: Fonts, Effects, Looks, Flow, Settings or Help. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Alt-P | - | Opens the Problems screen over what is open here, as File › Problems does. |
| Click on a menu's name | - | Opens that menu over what is open here. |
| Click on a tab's name | - | Goes to that tab. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Click on the top row's counts | - | A click on the problems count opens the Problems screen over what is open here. A click on the count not saved opens Show changes there. |

## `flow.card.list`

The list box under a line of the card: the looks, the VTs or the number of consoles to choose from.

**Open it:** Enter on a card's look, VTs or consoles.

**Leave it:** Enter picks and Esc closes, both to flow.card.

| Key | Shown as | What it does |
|---|---|---|
| Up | move | Moves to the item above. |
| Down | move | Moves to the item below. |
| Home | first | Goes to the first item. |
| End | last | Goes to the last item. |
| PgUp | page up | Moves up by a page. |
| PgDn | page down | Moves down by a page. |
| Enter | pick | Keeps the highlighted choice as one change and closes the list box. On Other…, lets you type a value instead. |
| Esc | back | Closes the list without making a selection. |
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Shift-Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| Click | - | Unavailable until you press [Esc] to close the current view. |
| Wheel up | - | Acts as [Up] does in what is open. |
| Wheel down | - | Acts as [Down] does in what is open. |
| . | More | Opens a menu of actions that do not fit on the action bar. Unavailable when all actions fit. |
| Click on a choice | - | Picks the choice. A click on the choice already picked keeps it, as [Enter] does. |
| Ctrl-F, ? | Search | Opens the search row on the list box's choices, which filters them as you type. [Enter] there picks the highlighted choice, and [Esc] closes the search and keeps the list box open. |
| Ctrl-Z | Undo | Undoes the last change and identifies it without closing the current view. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it without closing the current view. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |
| Ctrl-S | - | Opens Save's review, as [Ctrl+S] on a tab does. What is open here stays open, and [Esc] in the review comes back to it. |
| Alt-F | - | Opens the File menu over what is open here. |
| Alt-A | - | Opens the Actions menu over what is open here. |
| Alt-N, Alt-E, Alt-L, Alt-O, Alt-S, Alt-H | - | Opens the tab whose letter is underlined: Fonts, Effects, Looks, Flow, Settings or Help. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Alt-P | - | Opens the Problems screen over what is open here, as File › Problems does. |
| Click on a menu's name | - | Opens that menu over what is open here. |
| Click on a tab's name | - | Goes to that tab. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Click on the top row's counts | - | A click on the problems count opens the Problems screen over what is open here. A click on the count not saved opens Show changes there. |

## `flow.card.typing`

A field of a terminal card being typed: the new terminal's name, or a login command.

**Open it:** Enter on the name field of NEW ROUTE's card, or on a choice of a card that is typed, such as Other… on the login line.

**Leave it:** Enter keeps it and Esc drops it, both to the card.

| Key | Shown as | What it does |
|---|---|---|
| q | - | Types the letter q. |
| Esc | cancel | Discards the text you entered and goes back. |
| Tab | - | Unavailable while typing. |
| Shift-Tab | - | Unavailable while typing. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| Enter | keep | Keeps the value you typed. |
| Backspace | delete | Deletes the character before the cursor. |
| any letter | type | Types the letter. |
| Click | - | Unavailable while typing. |
| Wheel up, Wheel down | - | Unavailable while typing. |
| Ctrl-Z | - | Unavailable while typing. Press [Esc] to discard the text you entered. |
| Ctrl-Y | - | Unavailable while typing. |
| F1 | - | Unavailable while typing. |
| Ctrl-F | - | Unavailable while you type a value, or in Find. |

## `flow.new-card`

NEW ROUTE's terminal card: the new terminal's name, its settings, and the displays and inputs it takes.

**Open it:** Enter on NEW ROUTE's terminal box.

**Leave it:** Esc to flow.

| Key | Shown as | What it does |
|---|---|---|
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Esc | back | Goes back, with the same item highlighted. |
| Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Shift-Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| Enter | - | On the VTs, shows the VTs to choose from as a list box under the line. On a display or an input device, which the card lists one to a line, takes it out of NEW ROUTE. |
| Enter | - | On the card's look, shows the looks to choose from as a list box under the line: the default look first, then the draft's looks. |
| action bar | - | Shows a button for each action here, its key in brackets. Where the buttons do not fit, the bar leaves out the lowest first, and ends with [.] More. |
| . | More | Opens a menu of actions that do not fit on the action bar. Unavailable when all actions fit. |
| Up | move | Moves to the field above. |
| Down | move | Moves to the field below. |
| Left | choose | Steps the highlighted field to its choice before. |
| Right | choose | Steps the highlighted field to its next choice. |
| Enter | set | Sets the highlighted field to the choice under the cursor. Where that choice is typed, lets you type a value, such as the new display group's name or a login command. |
| Click | - | Unavailable until you press [Esc] to close the current view. |
| Wheel up | - | Acts as [Up] does in what is open. |
| Wheel down | - | Acts as [Down] does in what is open. |
| Ctrl-Z | Undo | Undoes the last change and identifies it without closing the current view. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it without closing the current view. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |
| Ctrl-F, ? | Find | Opens Find above what is open here, which offers no search of its own. [Esc] from Find comes back here, and [Enter] on a match closes what is open and goes to the item. |
| Ctrl-S | - | Opens Save's review, as [Ctrl+S] on a tab does. What is open here stays open, and [Esc] in the review comes back to it. |
| Alt-F | - | Opens the File menu over what is open here. |
| Alt-A | - | Opens the Actions menu over what is open here. |
| Alt-N, Alt-E, Alt-L, Alt-O, Alt-S, Alt-H | - | Opens the tab whose letter is underlined: Fonts, Effects, Looks, Flow, Settings or Help. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Alt-P | - | Opens the Problems screen over what is open here, as File › Problems does. |
| Click on a menu's name | - | Opens that menu over what is open here. |
| Click on a tab's name | - | Goes to that tab. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Click on the top row's counts | - | A click on the problems count opens the Problems screen over what is open here. A click on the count not saved opens Show changes there. |

## `flow.maker`

A part maker: a template's choices, or an empty place in NEW ROUTE.

**Open it:** Enter on a template in PARTS or an empty place in NEW ROUTE.

**Leave it:** Esc to flow; Enter on a choice that makes a part goes to flow.

| Key | Shown as | What it does |
|---|---|---|
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Esc | back | Goes back, with the same item highlighted. |
| Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Shift-Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| action bar | - | Shows a button for each action here, its key in brackets. Where the buttons do not fit, the bar leaves out the lowest first, and ends with [.] More. |
| . | More | Opens a menu of actions that do not fit on the action bar. Unavailable when all actions fit. |
| Up | move | Moves to the choice above. |
| Down | move | Moves to the choice below. |
| Enter | choose | Makes the part from the highlighted choice, or opens the list of values for a choice that filters. |
| Home | first | Goes to the first line. |
| End | last | Goes to the last line. |
| PgUp | page up | Moves up by a page. |
| PgDn | page down | Moves down by a page. |
| Click | - | Unavailable until you press [Esc] to close the current view. |
| Wheel up | - | Acts as [Up] does in what is open. |
| Wheel down | - | Acts as [Down] does in what is open. |
| Ctrl-Z | Undo | Undoes the last change and identifies it without closing the current view. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it without closing the current view. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |
| Ctrl-F, ? | Find | Opens Find above what is open here, which offers no search of its own. [Esc] from Find comes back here, and [Enter] on a match closes what is open and goes to the item. |
| Ctrl-S | - | Opens Save's review, as [Ctrl+S] on a tab does. What is open here stays open, and [Esc] in the review comes back to it. |
| Alt-F | - | Opens the File menu over what is open here. |
| Alt-A | - | Opens the Actions menu over what is open here. |
| Alt-N, Alt-E, Alt-L, Alt-O, Alt-S, Alt-H | - | Opens the tab whose letter is underlined: Fonts, Effects, Looks, Flow, Settings or Help. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Alt-P | - | Opens the Problems screen over what is open here, as File › Problems does. |
| Click on a menu's name | - | Opens that menu over what is open here. |
| Click on a tab's name | - | Goes to that tab. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Click on the top row's counts | - | A click on the problems count opens the Problems screen over what is open here. A click on the count not saved opens Show changes there. |

## `flow.maker.picker`

The filter picker, opened as the list box over the part maker: each value of a match with the devices it matches now, and Other… last.

**Open it:** Enter on a choice that filters.

**Leave it:** Esc to flow.maker; Enter on a value picks it and goes to flow.

| Key | Shown as | What it does |
|---|---|---|
| Up | move | Moves to the item above. |
| Down | move | Moves to the item below. |
| Home | first | Goes to the first item. |
| End | last | Goes to the last item. |
| PgUp | page up | Moves up by a page. |
| PgDn | page down | Moves down by a page. |
| Enter | pick | Keeps the highlighted choice as one change and closes the list box. On Other…, lets you type a value instead. |
| Esc | back | Closes the list without making a selection. |
| Click on a choice | - | Picks the choice. A click on the choice already picked keeps it, as [Enter] does. |
| Enter | choose | Picks the highlighted value. Each device the value matches shows on a row of its own, indented under the value. |
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Shift-Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| Click | - | Unavailable until you press [Esc] to close the current view. |
| Wheel up | - | Acts as [Up] does in what is open. |
| Wheel down | - | Acts as [Down] does in what is open. |
| . | More | Opens a menu of actions that do not fit on the action bar. Unavailable when all actions fit. |
| Ctrl-Z | Undo | Undoes the last change and identifies it without closing the current view. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it without closing the current view. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |
| Ctrl-F, ? | Find | Opens Find above what is open here, which offers no search of its own. [Esc] from Find comes back here, and [Enter] on a match closes what is open and goes to the item. |
| Ctrl-S | - | Opens Save's review, as [Ctrl+S] on a tab does. What is open here stays open, and [Esc] in the review comes back to it. |
| Alt-F | - | Opens the File menu over what is open here. |
| Alt-A | - | Opens the Actions menu over what is open here. |
| Alt-N, Alt-E, Alt-L, Alt-O, Alt-S, Alt-H | - | Opens the tab whose letter is underlined: Fonts, Effects, Looks, Flow, Settings or Help. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Alt-P | - | Opens the Problems screen over what is open here, as File › Problems does. |
| Click on a menu's name | - | Opens that menu over what is open here. |
| Click on a tab's name | - | Goes to that tab. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Click on the top row's counts | - | A click on the problems count opens the Problems screen over what is open here. A click on the count not saved opens Show changes there. |

## `flow.maker.picker.typing`

A value being typed after Other….

**Open it:** Enter on Other….

**Leave it:** Enter adds the value and goes to flow; Esc drops it and goes to flow.maker.picker.

| Key | Shown as | What it does |
|---|---|---|
| q | - | Types the letter q. |
| Esc | cancel | Discards the text you entered and goes back. |
| Tab | - | Unavailable while typing. |
| Shift-Tab | - | Unavailable while typing. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| Enter | keep | Keeps the value you typed. |
| Backspace | delete | Deletes the character before the cursor. |
| any letter | type | Types the letter. |
| Click | - | Unavailable while typing. |
| Wheel up, Wheel down | - | Unavailable while typing. |
| Ctrl-Z | - | Unavailable while typing. Press [Esc] to discard the text you entered. |
| Ctrl-Y | - | Unavailable while typing. |
| F1 | - | Unavailable while typing. |
| Ctrl-F | - | Unavailable while you type a value, or in Find. |

## `flow.others`

The folded list of the inputs that are neither keyboards nor pointers.

**Open it:** Enter on the box of other inputs.

**Leave it:** Esc to flow.

| Key | Shown as | What it does |
|---|---|---|
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Esc | back | Goes back, with the same item highlighted. |
| Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Shift-Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| action bar | - | Shows a button for each action here, its key in brackets. Where the buttons do not fit, the bar leaves out the lowest first, and ends with [.] More. |
| . | More | Opens a menu of actions that do not fit on the action bar. Unavailable when all actions fit. |
| Click | - | Unavailable until you press [Esc] to close the current view. |
| Wheel up | - | Acts as [Up] does in what is open. |
| Wheel down | - | Acts as [Down] does in what is open. |
| Ctrl-Z | Undo | Undoes the last change and identifies it without closing the current view. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it without closing the current view. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |
| Ctrl-F, ? | Find | Opens Find above what is open here, which offers no search of its own. [Esc] from Find comes back here, and [Enter] on a match closes what is open and goes to the item. |
| Ctrl-S | - | Opens Save's review, as [Ctrl+S] on a tab does. What is open here stays open, and [Esc] in the review comes back to it. |
| Alt-F | - | Opens the File menu over what is open here. |
| Alt-A | - | Opens the Actions menu over what is open here. |
| Alt-N, Alt-E, Alt-L, Alt-O, Alt-S, Alt-H | - | Opens the tab whose letter is underlined: Fonts, Effects, Looks, Flow, Settings or Help. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Alt-P | - | Opens the Problems screen over what is open here, as File › Problems does. |
| Click on a menu's name | - | Opens that menu over what is open here. |
| Click on a tab's name | - | Goes to that tab. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Click on the top row's counts | - | A click on the problems count opens the Problems screen over what is open here. A click on the count not saved opens Show changes there. |

## `flow.policy`

The list box of the policies under CONFIGURATION's heading: open and closed, each with what vtium does with an input device that no rule names.

**Open it:** C on the Flow page.

**Leave it:** Enter sets the highlighted policy and Esc closes, both to flow.

| Key | Shown as | What it does |
|---|---|---|
| Up | move | Moves to the item above. |
| Down | move | Moves to the item below. |
| Home | first | Goes to the first item. |
| End | last | Goes to the last item. |
| Enter | pick | Keeps the highlighted choice as one change and closes the list box. On Other…, lets you type a value instead. |
| Esc | back | Closes the list without making a selection. |
| Click on a choice | - | Picks the choice. A click on the choice already picked keeps it, as [Enter] does. |
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Shift-Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| Click | - | Unavailable until you press [Esc] to close the current view. |
| Wheel up | - | Acts as [Up] does in what is open. |
| Wheel down | - | Acts as [Down] does in what is open. |
| . | More | Opens a menu of actions that do not fit on the action bar. Unavailable when all actions fit. |
| Ctrl-Z | Undo | Undoes the last change and identifies it without closing the current view. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it without closing the current view. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |
| Ctrl-S | - | Opens Save's review, as [Ctrl+S] on a tab does. What is open here stays open, and [Esc] in the review comes back to it. |
| Alt-F | - | Opens the File menu over what is open here. |
| Alt-A | - | Opens the Actions menu over what is open here. |
| Alt-N, Alt-E, Alt-L, Alt-O, Alt-S, Alt-H | - | Opens the tab whose letter is underlined: Fonts, Effects, Looks, Flow, Settings or Help. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Alt-P | - | Opens the Problems screen over what is open here, as File › Problems does. |
| Click on a menu's name | - | Opens that menu over what is open here. |
| Click on a tab's name | - | Goes to that tab. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Click on the top row's counts | - | A click on the problems count opens the Problems screen over what is open here. A click on the count not saved opens Show changes there. |

## `looks`

The Looks tab: the looks, the font sets, the color schemes and the installed pointer themes, as four groups of one list, with a preview of the highlighted look, font set, color scheme or pointer theme. This node is the list while a look or a font set is highlighted.

**Open it:** Tab from effects, Shift-Tab from flow; 3 from any tab with nothing open.

**Leave it:** Tab to flow, Shift-Tab to effects; a digit to another tab.

| Key | Shown as | What it does |
|---|---|---|
| Enter | open | On a look, opens its card. On a font set, a color scheme or a pointer theme, opens its detail. |
| n | new | Among the looks, makes a new look and lets you type its name. Among the font sets, opens the form for a new font set. |
| r | remove | On a look of your own, asks whether to remove it. On a built-in look, says that it stays. On a font set, marks it for removal at the next save, or takes the mark back. |
| e | Edit | On a font set of your own, opens the font set's form, filled in with its roles from its file. [Enter] on the form's last row writes the changed font set into the configuration as one change. On a font set that ships with vtium, opens the form filled in from it, under a copy's name. So [Enter] adds a copy, and the shipped set never changes in place. On a font set removed at the next save, says why the form does not open. On a look, says that Edit acts on a font set. |
| c | Copy | On a font set, lets you type the name of a copy. vtium-config offers a name that no font set has. [Enter] makes the copy as one change. On a look, built in or your own, makes a copy of your own as one change, with every key that the look sets. vtium-config offers a name that no look has, and lets you type the copy's name. |
| F2 | Rename | On a font set of your own, lets you type its new name. [Enter] renames the font set as one change. Each font-name line of vtium.conf that named the old name then names the new one. vtium-config refuses a name that a font set cannot have, or that a font set has already, and gives the reason. On a font set that ships with vtium, says why the font set cannot be renamed. On a look of your own, lets you type its new name. [Enter] renames the look as one change, and each display group that named the old name then names the new one. vtium-config refuses a name that a built-in look or another look has, and gives the reason. On a built-in look, says why the look cannot be renamed. |
| Ctrl-F, ? | Search | Opens the search row on this screen's list, which filters the list as you type. [Ctrl+F] again, in the search row, opens Find over every tab with what you typed. |
| u | use | Asks vtium to try the selected look on this console. vtium draws the whole look at once, and its banner counts down. [k] in the banner keeps the look until you log out. The configuration then gives it to the console's display group, as one change that is not saved. Any other key, or the end of the countdown, puts the console back and takes the change back. A look that needs fonts that only Save installs waits for [Ctrl+S] Save. For a font set, color scheme, or pointer theme, a message explains that Use requires a look. |
| p | picture \| sample | On a look or a font set, switches the preview between the sample characters and the picture of the console. On a font set that vtium cannot read, also says that the font set has no preview. |
| w | text area size set by programs | While the draft leaves allow-window-ops off, asks whether to turn it on. The Settings tab calls allow-window-ops Text area size set by programs. The key lets programs resize the console's grid. [y] turns allow-window-ops on in the draft, and any other answer changes nothing. When the draft already turns allow-window-ops on, [w] asks nothing and says so. |
| Ctrl-S | Save | Opens Save's review of what Save changes in /etc/vtium/vtium.conf. [Ctrl+S] there saves. |
| Ctrl-R | - | Opens History from any screen but History's own, in File's menu: the snapshots of /etc/vtium/vtium.conf that saves replaced, newest first. [Esc] closes the list and the menu. |
| Ctrl-Z | Undo | Undoes the last change and identifies it, or reports that there is nothing to undo. |
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Esc | - | Unavailable here. |
| Tab | next tab | Moves to the next tab. |
| Shift-Tab | tab before | Moves to the tab before. |
| 1 | go to tab | Opens the Fonts tab. |
| 2 | go to tab | Opens the Effects tab. |
| 4 | go to tab | Opens the Flow tab. |
| 5 | go to tab | Opens the Settings tab. |
| 6 | go to tab | Opens the Help tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| o | - | Unavailable here. |
| action bar | - | Shows a button for each action here, its key in brackets. Where the buttons do not fit, the bar leaves out the lowest first, and ends with [.] More. |
| . | More | Opens a menu of actions that do not fit on the action bar. Unavailable when all actions fit. |
| Up | move | Moves to the item above. |
| Down | move | Moves to the item below. |
| Home | first | Goes to the first item. |
| End | last | Goes to the last item. |
| PgUp | page up | Moves up by a page. |
| PgDn | page down | Moves down by a page. |
| Alt-F | File | Opens the File menu for managing configuration files. |
| Alt-A | Actions | Opens the Actions menu, which holds what acts at once on this machine or on the console. |
| Alt-N, Alt-E, Alt-L, Alt-O, Alt-S, Alt-H | go to tab | Opens the tab whose letter is underlined: Fonts, Effects, Looks, Flow, Settings or Help. |
| F10 | Menu | Opens the menu bar on the File menu. |
| Click on a menu's name | - | Opens that menu. |
| Click on a tab's name | - | Goes to that tab. |
| Click on a row of a list | - | Highlights the row. A click on the highlighted row opens it, as [Enter] does. |
| Click on a button of the action bar | - | Does what the button's key does. |
| Alt-P | Problems | Opens the Problems screen, as File › Problems does: every problem the check finds, with its place and its whole text. |
| Click on the top row's counts | - | A click on the problems count opens the Problems screen, and a click on the count not saved opens Show changes. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it, or reports that there is nothing to redo. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |

## `looks-resources`

The Looks tab's list while a color scheme or a pointer theme is highlighted. [Space] activates or deactivates it. On a color scheme, [n], [c], [e], [F2] and [r] make a new scheme, copy it, edit it, rename it and remove it, and [u], which acts on a look, and [p], which acts on a look or a font set, do nothing. Its id has no dot because it is the Looks tab with nothing open, not a level open over it.

**Open it:** Up, Down, Home, End, PgUp or PgDn in looks onto a color scheme or a pointer theme; Esc from looks.scheme-name or looks.scheme-edit, and Enter on a name typed for New, Copy or Rename.

**Leave it:** The same keys onto a look or a font set go to looks; Tab to flow, Shift-Tab to effects; a digit to another tab.

| Key | Shown as | What it does |
|---|---|---|
| Space | activate | On a color map, a shader, a color scheme file or a pointer theme, activates the item, or deactivates the item when it is active. vtium-config activates a pointer theme by its folder, with every file in it. A deactivation asks first when a look uses the item. On the built-in font or a built-in color scheme, does nothing. On a vtlook or a filter line, says why [Space] does nothing there. Shows on the bar only where [Space] acts. |
| Enter | open | On a look, opens its card. On a font set, a color scheme or a pointer theme, opens its detail. |
| n | New | On a color scheme, lets you type the name of a new color scheme of your own. The new scheme starts from the colors of legacy, vtium's default scheme. [Enter] makes the scheme, active, as one change, and [Esc] makes nothing. On a pointer theme, does nothing. |
| c | Copy | On a color scheme, built in, shipped or your own, lets you type the name of a copy. vtium-config offers a name that no scheme has. [Enter] makes the copy, active, as one change. On a scheme that does not read, says why the scheme cannot be copied. On a pointer theme, does nothing. |
| e | Edit | On a color scheme of your own, opens the scheme's editor. The editor sets the 16 colors, foreground, background, cursor and selection, each with its swatch. On a built-in or shipped scheme, first lets you type the name of a copy, as [c] does. The editor then opens on the copy, so a shipped scheme never changes in place. On a scheme removed at the next save, says why the editor does not open. On a pointer theme, does nothing. |
| F2 | Rename | On a color scheme of your own, lets you type its new name. [Enter] renames the scheme as one change, with its activation. Each line of vtium.conf that named the old name then names the new one. vtium-config refuses a name that a color scheme cannot have, or that a scheme has already, and gives the reason. On a built-in or shipped scheme, says why the scheme cannot be renamed. On a pointer theme, does nothing. |
| r | Remove | On a color scheme of your own, asks once whether to remove the scheme, and names the looks that use it. [y] removes the scheme as one change. Each line of vtium.conf that named the scheme then goes back to vtium.conf's scheme. On a scheme that the configuration removes at the next save, takes the mark back. On a built-in or shipped scheme, says why the scheme cannot be removed. On a pointer theme, does nothing. |
| Ctrl-F, ? | Search | Opens the search row on this screen's list, which filters the list as you type. [Ctrl+F] again, in the search row, opens Find over every tab with what you typed. |
| Ctrl-S | Save | Opens Save's review of what Save changes in /etc/vtium/vtium.conf. [Ctrl+S] there saves. |
| Ctrl-R | - | Opens History from any screen but History's own, in File's menu: the snapshots of /etc/vtium/vtium.conf that saves replaced, newest first. [Esc] closes the list and the menu. |
| Ctrl-Z | Undo | Undoes the last change and identifies it, or reports that there is nothing to undo. |
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Esc | - | Unavailable here. |
| Tab | next tab | Moves to the next tab. |
| Shift-Tab | tab before | Moves to the tab before. |
| 1 | go to tab | Opens the Fonts tab. |
| 2 | go to tab | Opens the Effects tab. |
| 4 | go to tab | Opens the Flow tab. |
| 5 | go to tab | Opens the Settings tab. |
| 6 | go to tab | Opens the Help tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| u, p | - | Does nothing here, because [u] acts on a look and [p] on a look or a font set. |
| o | - | Unavailable here. |
| action bar | - | Shows a button for each action here, its key in brackets. Where the buttons do not fit, the bar leaves out the lowest first, and ends with [.] More. |
| . | More | Opens a menu of actions that do not fit on the action bar. Unavailable when all actions fit. |
| Up | move | Moves to the item above. |
| Down | move | Moves to the item below. |
| Home | first | Goes to the first item. |
| End | last | Goes to the last item. |
| PgUp | page up | Moves up by a page. |
| PgDn | page down | Moves down by a page. |
| Alt-F | File | Opens the File menu for managing configuration files. |
| Alt-A | Actions | Opens the Actions menu, which holds what acts at once on this machine or on the console. |
| Alt-N, Alt-E, Alt-L, Alt-O, Alt-S, Alt-H | go to tab | Opens the tab whose letter is underlined: Fonts, Effects, Looks, Flow, Settings or Help. |
| F10 | Menu | Opens the menu bar on the File menu. |
| Click on a menu's name | - | Opens that menu. |
| Click on a tab's name | - | Goes to that tab. |
| Click on a row of a list | - | Highlights the row. A click on the highlighted row opens it, as [Enter] does. |
| Click on a button of the action bar | - | Does what the button's key does. |
| Alt-P | Problems | Opens the Problems screen, as File › Problems does: every problem the check finds, with its place and its whole text. |
| Click on the top row's counts | - | A click on the problems count opens the Problems screen, and a click on the count not saved opens Show changes. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it, or reports that there is nothing to redo. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |

## `looks.look`

A look's card: its name, font set, size, color scheme, vtlook, pointer theme and the smallest character cell its font may draw in, a line that names the character cell and the grid its size gives on the display, and below them what the look still misses, by role.

**Open it:** Enter on a look, or n or c among the looks, which opens the card with its name being typed.

**Leave it:** Esc to looks, with each change kept.

| Key | Shown as | What it does |
|---|---|---|
| Left | change | Steps the highlighted line to its choice before. |
| Right | change | Steps the highlighted line to its next choice. |
| Enter | choose | On the look's name, lets you type a new name, and on a built-in look's name, says that it stays. On the smallest cell, lets you type any, or a width and a height in pixels such as 8x16. On Used by, makes this look the console's look in the draft, and Save installs it. |
| Esc | back | Returns to the list with the look highlighted. Each change goes into the draft as soon as you make it. |
| A | Activate | Activates this look's fonts that are installed and trusted but not active, as one change. Shows only while the look has such a font. |
| f | Fix | Plays the fix of the problem that the look's card shows. The fix comes from the same fixes table as the Problems screen. For fonts that are not active, the fix is the card's Activate, as one change, which Undo takes back. A fix that only goes to the place says what to do there, and a fix that cannot run says why. Shows only while the card shows a problem. |
| n | next | Opens the card of the next look in the list, with the same line highlighted. You go from one look to the next without the list. On the last look, does nothing. |
| p | previous | Opens the card of the look before this one in the list, with the same line highlighted. On the first look, does nothing. |
| u | Try it now | Asks vtium to try this look on this console, as [u] in the list does. Shows only on a vtium console. |
| Ctrl-Z | Undo | Undoes the last change and identifies it without closing the current view. |
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Shift-Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| action bar | - | Shows a button for each action here, its key in brackets. Where the buttons do not fit, the bar leaves out the lowest first, and ends with [.] More. |
| . | More | Opens a menu of actions that do not fit on the action bar. Unavailable when all actions fit. |
| Up | move | Moves to the line above. |
| Down | move | Moves to the line below. |
| Enter | choose | On the look's font set, shows the font sets to choose from as a list. |
| Enter | choose | On the look's size, shows the sizes that the look's fonts supply as a list. |
| Enter | choose | On the look's color scheme, shows the color schemes as a list. First comes the one that vtium.conf sets, which leaves the look's own unset. Then come the built-in schemes, then the active scheme files. |
| Enter | choose | On the look's vtlook, shows the vtlooks as a list in the Effects tab's order: No filter first, then the presets, then the administrator's vtlooks. A vtlook that does not read shows why, such as a vtlook that names a color map that is not active. The look can still pick that vtlook. A new look starts on No filter. |
| Enter | choose | On the look's pointer theme, shows a list of pointer themes. First comes the theme that vtium.conf names, which leaves the look's own unset. Then comes each active pointer theme, with vtium's own pictures first. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it without closing the current view. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |
| Ctrl-F, ? | Find | Opens Find above what is open here, which offers no search of its own. [Esc] from Find comes back here, and [Enter] on a match closes what is open and goes to the item. |
| Ctrl-S | - | Opens Save's review, as [Ctrl+S] on a tab does. What is open here stays open, and [Esc] in the review comes back to it. |
| Alt-F | - | Opens the File menu over what is open here. |
| Alt-A | - | Opens the Actions menu over what is open here. |
| Alt-N, Alt-E, Alt-L, Alt-O, Alt-S, Alt-H | - | Opens the tab whose letter is underlined: Fonts, Effects, Looks, Flow, Settings or Help. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Alt-P | - | Opens the Problems screen over what is open here, as File › Problems does. |
| Click on a menu's name | - | Opens that menu over what is open here. |
| Click on a tab's name | - | Goes to that tab. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Click on the top row's counts | - | A click on the problems count opens the Problems screen over what is open here. A click on the count not saved opens Show changes there. |

## `looks.look.list`

The list box under a line of the look's card: font sets, the sizes the fonts supply, color schemes, vtlooks or active pointer themes. Beside the sizes, a line names the character cell and the grid of the highlighted size.

**Open it:** Enter on a line of the look's card other than its name.

**Leave it:** Enter picks and Esc closes, both to looks.look.

| Key | Shown as | What it does |
|---|---|---|
| Up | move | Moves to the item above. |
| Down | move | Moves to the item below. |
| Home | first | Goes to the first item. |
| End | last | Goes to the last item. |
| PgUp | page up | Moves up by a page. |
| PgDn | page down | Moves down by a page. |
| Enter | pick | Keeps the highlighted choice as one change and closes the list box. On Other…, lets you type a value instead. |
| Esc | back | Closes the list without making a selection. |
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Shift-Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| . | More | Opens a menu of actions that do not fit on the action bar. Unavailable when all actions fit. |
| Click on a choice | - | Picks the choice. A click on the choice already picked keeps it, as [Enter] does. |
| Ctrl-F, ? | Search | Opens the search row on the list box's choices, which filters them as you type. [Enter] there picks the highlighted choice, and [Esc] closes the search and keeps the list box open. |
| Ctrl-Z | Undo | Undoes the last change and identifies it without closing the current view. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it without closing the current view. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |
| Ctrl-S | - | Opens Save's review, as [Ctrl+S] on a tab does. What is open here stays open, and [Esc] in the review comes back to it. |
| Alt-F | - | Opens the File menu over what is open here. |
| Alt-A | - | Opens the Actions menu over what is open here. |
| Alt-N, Alt-E, Alt-L, Alt-O, Alt-S, Alt-H | - | Opens the tab whose letter is underlined: Fonts, Effects, Looks, Flow, Settings or Help. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Alt-P | - | Opens the Problems screen over what is open here, as File › Problems does. |
| Click on a menu's name | - | Opens that menu over what is open here. |
| Click on a tab's name | - | Goes to that tab. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Click on the top row's counts | - | A click on the problems count opens the Problems screen over what is open here. A click on the count not saved opens Show changes there. |

## `looks.look.typing`

The look's name, or its smallest character cell, being typed.

**Open it:** Enter on the name or the smallest cell of the look's card; n or c among the looks.

**Leave it:** Enter keeps it and Esc drops it, both to looks.look.

| Key | Shown as | What it does |
|---|---|---|
| q | - | Types the letter q. |
| Esc | cancel | Discards the text you entered and goes back. |
| Tab | - | Unavailable while typing. |
| Shift-Tab | - | Unavailable while typing. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| Enter | keep | Keeps the value you typed. |
| Backspace | delete | Deletes the character before the cursor. |
| any letter | type | Types the letter. |
| Ctrl-Z | - | Unavailable while typing. Press [Esc] to discard the text you entered. |
| Ctrl-Y | - | Unavailable while typing. |
| F1 | - | Unavailable while typing. |
| Ctrl-F | - | Unavailable while you type a value, or in Find. |

## `looks.font-set`

A font set's detail, read-only: its fonts by role, what it still misses by role, and the looks that use it.

**Open it:** Enter on a font set.

**Leave it:** Esc to looks.

| Key | Shown as | What it does |
|---|---|---|
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Esc | back | Goes back, with the same item highlighted. |
| f | Fix | Plays the fix of the problem that the font set's detail shows. The fix comes from the same fixes table as the Problems screen. For fonts that are not active, the fix is Activate needed fonts on the Fonts tab, as one change, which Undo takes back. A fix that only goes to the place says what to do there, and a fix that cannot run says why. Shows only while the detail shows a problem. |
| Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Shift-Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| action bar | - | Shows a button for each action here, its key in brackets. Where the buttons do not fit, the bar leaves out the lowest first, and ends with [.] More. |
| . | More | Opens a menu of actions that do not fit on the action bar. Unavailable when all actions fit. |
| Up | scroll | Scrolls the detail up by a line. |
| Down | scroll | Scrolls the detail down by a line. |
| Ctrl-Z | Undo | Undoes the last change and identifies it without closing the current view. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it without closing the current view. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |
| Ctrl-F, ? | Find | Opens Find above what is open here, which offers no search of its own. [Esc] from Find comes back here, and [Enter] on a match closes what is open and goes to the item. |
| Ctrl-S | - | Opens Save's review, as [Ctrl+S] on a tab does. What is open here stays open, and [Esc] in the review comes back to it. |
| Alt-F | - | Opens the File menu over what is open here. |
| Alt-A | - | Opens the Actions menu over what is open here. |
| Alt-N, Alt-E, Alt-L, Alt-O, Alt-S, Alt-H | - | Opens the tab whose letter is underlined: Fonts, Effects, Looks, Flow, Settings or Help. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Alt-P | - | Opens the Problems screen over what is open here, as File › Problems does. |
| Click on a menu's name | - | Opens that menu over what is open here. |
| Click on a tab's name | - | Goes to that tab. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Click on the top row's counts | - | A click on the problems count opens the Problems screen over what is open here. A click on the count not saved opens Show changes there. |

## `looks.palette`

A color scheme's detail, read-only: its file, or built in; whether it is active, its trust mark and the check it fails; the looks that use it; and its 16 colors beside text in its foreground on its background.

**Open it:** Enter on a color scheme.

**Leave it:** Esc to looks-resources.

| Key | Shown as | What it does |
|---|---|---|
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Esc | back | Goes back, with the same item highlighted. |
| Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Shift-Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| action bar | - | Shows a button for each action here, its key in brackets. Where the buttons do not fit, the bar leaves out the lowest first, and ends with [.] More. |
| . | More | Opens a menu of actions that do not fit on the action bar. Unavailable when all actions fit. |
| Up | scroll | Scrolls the detail up by a line. |
| Down | scroll | Scrolls the detail down by a line. |
| Ctrl-Z | Undo | Undoes the last change and identifies it without closing the current view. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it without closing the current view. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |
| Ctrl-F, ? | Find | Opens Find above what is open here, which offers no search of its own. [Esc] from Find comes back here, and [Enter] on a match closes what is open and goes to the item. |
| Ctrl-S | - | Opens Save's review, as [Ctrl+S] on a tab does. What is open here stays open, and [Esc] in the review comes back to it. |
| Alt-F | - | Opens the File menu over what is open here. |
| Alt-A | - | Opens the Actions menu over what is open here. |
| Alt-N, Alt-E, Alt-L, Alt-O, Alt-S, Alt-H | - | Opens the tab whose letter is underlined: Fonts, Effects, Looks, Flow, Settings or Help. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Alt-P | - | Opens the Problems screen over what is open here, as File › Problems does. |
| Click on a menu's name | - | Opens that menu over what is open here. |
| Click on a tab's name | - | Goes to that tab. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Click on the top row's counts | - | A click on the problems count opens the Problems screen over what is open here. A click on the count not saved opens Show changes there. |

## `looks.pointer`

A pointer theme's detail, read-only: its folder, whether the folder is active, its trust mark and the check it fails, and the looks that use it.

**Open it:** Enter on a pointer theme.

**Leave it:** Esc to looks-resources.

| Key | Shown as | What it does |
|---|---|---|
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Esc | back | Goes back, with the same item highlighted. |
| Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Shift-Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| action bar | - | Shows a button for each action here, its key in brackets. Where the buttons do not fit, the bar leaves out the lowest first, and ends with [.] More. |
| . | More | Opens a menu of actions that do not fit on the action bar. Unavailable when all actions fit. |
| Up | scroll | Scrolls the detail up by a line. |
| Down | scroll | Scrolls the detail down by a line. |
| Ctrl-Z | Undo | Undoes the last change and identifies it without closing the current view. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it without closing the current view. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |
| Ctrl-F, ? | Find | Opens Find above what is open here, which offers no search of its own. [Esc] from Find comes back here, and [Enter] on a match closes what is open and goes to the item. |
| Ctrl-S | - | Opens Save's review, as [Ctrl+S] on a tab does. What is open here stays open, and [Esc] in the review comes back to it. |
| Alt-F | - | Opens the File menu over what is open here. |
| Alt-A | - | Opens the Actions menu over what is open here. |
| Alt-N, Alt-E, Alt-L, Alt-O, Alt-S, Alt-H | - | Opens the tab whose letter is underlined: Fonts, Effects, Looks, Flow, Settings or Help. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Alt-P | - | Opens the Problems screen over what is open here, as File › Problems does. |
| Click on a menu's name | - | Opens that menu over what is open here. |
| Click on a tab's name | - | Goes to that tab. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Click on the top row's counts | - | A click on the problems count opens the Problems screen over what is open here. A click on the count not saved opens Show changes there. |

## `looks.scheme-name`

A color scheme's name being typed: for a new scheme of your own, for a copy of the highlighted scheme, or for a scheme of your own renamed. The list stays at the left, and the right shows the name, the scheme the colors come from and those colors, and for a rename the lines of vtium.conf that follow the new name.

**Open it:** N, c or F2 on a color scheme; e on a built-in or shipped one.

**Leave it:** Enter makes the change as one change and goes to looks-resources, or after e to looks.scheme-edit; a refused name stays typed and the message line says why; Esc to looks-resources, and nothing changes.

| Key | Shown as | What it does |
|---|---|---|
| q | - | Types the letter q. |
| Esc | cancel | Discards the text you entered and goes back. |
| Tab | - | Unavailable while typing. |
| Shift-Tab | - | Unavailable while typing. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| Enter | keep | Keeps the value you typed. |
| Backspace | delete | Deletes the character before the cursor. |
| any letter | type | Types the letter. |
| Ctrl-Z | - | Unavailable while typing. Press [Esc] to discard the text you entered. |
| Ctrl-Y | - | Unavailable while typing. |
| F1 | - | Unavailable while typing. |
| Ctrl-F | - | Unavailable while you type a value, or in Find. |
| Ctrl-S | - | Opens Save's review, as [Ctrl+S] on a tab does. What is open here stays open, and [Esc] in the review comes back to it. |

## `looks.scheme-edit`

The editor of a color scheme of your own: its 16 colors in two columns, then the foreground beside the background and the cursor beside the selection, each with its swatch and its value as #rrggbb. Without color, the value shows in place of the swatch. The arrows move between the colors, [Enter] shows the highlighted color's choices, and [#] types it. Each color kept is one change.

**Open it:** E on a color scheme of your own; Enter on the name of the copy that e makes of a built-in or shipped scheme.

**Leave it:** Esc to looks-resources, with the scheme highlighted; Enter to looks.scheme-edit.list; # to looks.scheme-edit.typing.

| Key | Shown as | What it does |
|---|---|---|
| Up | move | Moves to the color above. |
| Down | move | Moves to the color below. |
| Left | move | Moves to the color in the left column. |
| Right | move | Moves to the color in the right column. |
| Enter | change | Shows the highlighted color's choices as a list. Type a color as #rrggbb… comes first, then the scheme's own 16 colors by name. For the cursor and the selection, the list also offers Not set. [Enter] keeps a color as one change, which [Ctrl+Z] takes back. |
| # | type hex | Lets you type the highlighted color as # and six hex digits, such as #1e90ff. [Enter] keeps the color as one change. A text that is not a color stays typed, and the message line says why. |
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Esc | back | Goes back, with the same item highlighted. |
| Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Shift-Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| action bar | - | Shows a button for each action here, its key in brackets. Where the buttons do not fit, the bar leaves out the lowest first, and ends with [.] More. |
| . | More | Opens a menu of actions that do not fit on the action bar. Unavailable when all actions fit. |
| Ctrl-Z | Undo | Undoes the last change and identifies it without closing the current view. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it without closing the current view. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |
| Ctrl-F, ? | Find | Opens Find above what is open here, which offers no search of its own. [Esc] from Find comes back here, and [Enter] on a match closes what is open and goes to the item. |
| Ctrl-S | - | Opens Save's review, as [Ctrl+S] on a tab does. What is open here stays open, and [Esc] in the review comes back to it. |
| Alt-F | - | Opens the File menu over what is open here. |
| Alt-A | - | Opens the Actions menu over what is open here. |
| Alt-N, Alt-E, Alt-L, Alt-O, Alt-S, Alt-H | - | Opens the tab whose letter is underlined: Fonts, Effects, Looks, Flow, Settings or Help. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Alt-P | - | Opens the Problems screen over what is open here, as File › Problems does. |
| Click on a menu's name | - | Opens that menu over what is open here. |
| Click on a tab's name | - | Goes to that tab. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Click on the top row's counts | - | A click on the problems count opens the Problems screen over what is open here. A click on the count not saved opens Show changes there. |

## `looks.scheme-edit.list`

The list box under a color of the color scheme editor: Type a color as #rrggbb…, then the scheme's own 16 colors by name, each with its swatch and value, and for the cursor and the selection, Not set.

**Open it:** Enter on a color of the color scheme editor.

**Leave it:** Enter on a named color or Not set keeps it as one change and goes to looks.scheme-edit; Enter on Type a color goes to looks.scheme-edit.typing; Esc closes, to looks.scheme-edit.

| Key | Shown as | What it does |
|---|---|---|
| Up | move | Moves to the item above. |
| Down | move | Moves to the item below. |
| Home | first | Goes to the first item. |
| End | last | Goes to the last item. |
| PgUp | page up | Moves up by a page. |
| PgDn | page down | Moves down by a page. |
| Enter | pick | Keeps the highlighted choice as one change and closes the list box. On Other…, lets you type a value instead. |
| Esc | back | Closes the list without making a selection. |
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Shift-Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| . | More | Opens a menu of actions that do not fit on the action bar. Unavailable when all actions fit. |
| Click on a choice | - | Picks the choice. A click on the choice already picked keeps it, as [Enter] does. |
| Ctrl-F, ? | Search | Opens the search row on the list box's choices, which filters them as you type. [Enter] there picks the highlighted choice, and [Esc] closes the search and keeps the list box open. |
| Ctrl-Z | Undo | Undoes the last change and identifies it without closing the current view. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it without closing the current view. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |
| Ctrl-S | - | Opens Save's review, as [Ctrl+S] on a tab does. What is open here stays open, and [Esc] in the review comes back to it. |
| Alt-F | - | Opens the File menu over what is open here. |
| Alt-A | - | Opens the Actions menu over what is open here. |
| Alt-N, Alt-E, Alt-L, Alt-O, Alt-S, Alt-H | - | Opens the tab whose letter is underlined: Fonts, Effects, Looks, Flow, Settings or Help. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Alt-P | - | Opens the Problems screen over what is open here, as File › Problems does. |
| Click on a menu's name | - | Opens that menu over what is open here. |
| Click on a tab's name | - | Goes to that tab. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Click on the top row's counts | - | A click on the problems count opens the Problems screen over what is open here. A click on the count not saved opens Show changes there. |

## `looks.scheme-edit.typing`

A color of the color scheme editor being typed, in the color's place, as # and six hex digits.

**Open it:** # on a color of the color scheme editor, or Enter on Type a color in its list box.

**Leave it:** Enter keeps the color as one change and goes to looks.scheme-edit; a text that is not a color stays typed and the message line says why; Esc to looks.scheme-edit, and nothing changes.

| Key | Shown as | What it does |
|---|---|---|
| q | - | Types the letter q. |
| Esc | cancel | Discards the text you entered and goes back. |
| Tab | - | Unavailable while typing. |
| Shift-Tab | - | Unavailable while typing. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| Enter | keep | Keeps the value you typed. |
| Backspace | delete | Deletes the character before the cursor. |
| any letter | type | Types the letter. |
| Ctrl-Z | - | Unavailable while typing. Press [Esc] to discard the text you entered. |
| Ctrl-Y | - | Unavailable while typing. |
| F1 | - | Unavailable while typing. |
| Ctrl-F | - | Unavailable while you type a value, or in Find. |

## `looks.new-frit`

The form for a new font set: a field for each role, from the text font to the fallback, then the font set's name (the views table's new-frit).

**Open it:** N among the font sets.

**Leave it:** Esc to looks, or, once the form holds a change, to any.question.confirm, which asks whether to throw the change away, and its y goes to looks; Enter on a role to looks.new-frit.list, and on the name to looks.new-frit.typing; its last row adds the font set and goes to looks.

| Key | Shown as | What it does |
|---|---|---|
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Esc | back | Once the form holds a change, asks whether to throw the change away. [y] throws it away and goes back. [Esc] keeps the form with every change. With nothing changed, goes back at once. |
| Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Shift-Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| action bar | - | Shows a button for each action here, its key in brackets. Where the buttons do not fit, the bar leaves out the lowest first, and ends with [.] More. |
| . | More | Opens a menu of actions that do not fit on the action bar. Unavailable when all actions fit. |
| Up | move | Moves to the field above. |
| Down | move | Moves to the field below. |
| Enter | add | On the name, lets you type it; on the last row, adds the new font set to the draft. |
| Home | first | Goes to the first row. |
| End | last | Goes to the last row. |
| PgUp | page up | Moves up by a page. |
| PgDn | page down | Moves down by a page. |
| Enter | choose | On a role's field, shows what can fill the role as a list to pick from. Other… comes first, to type a font, then the layers of the role and the active fonts that fit it. |
| Ctrl-Z | Undo | Undoes the last change and identifies it without closing the current view. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it without closing the current view. |
| F1 | About font sets | Opens what a font set is and what each role holds. |
| Ctrl-F, ? | Find | Opens Find above what is open here, which offers no search of its own. [Esc] from Find comes back here, and [Enter] on a match closes what is open and goes to the item. |
| Ctrl-S | - | Opens Save's review, as [Ctrl+S] on a tab does. What is open here stays open, and [Esc] in the review comes back to it. |
| Alt-F | - | Opens the File menu over what is open here. |
| Alt-A | - | Opens the Actions menu over what is open here. |
| Alt-N, Alt-E, Alt-L, Alt-O, Alt-S, Alt-H | - | Opens the tab whose letter is underlined: Fonts, Effects, Looks, Flow, Settings or Help. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Alt-P | - | Opens the Problems screen over what is open here, as File › Problems does. |
| Click on a menu's name | - | Opens that menu over what is open here. |
| Click on a tab's name | - | Goes to that tab. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Click on the top row's counts | - | A click on the problems count opens the Problems screen over what is open here. A click on the count not saved opens Show changes there. |

## `looks.new-frit.typing`

The font set's name being typed, or a font typed after Other… in a role's list.

**Open it:** Enter on the name; Enter on Other… in a role's list.

**Leave it:** Enter keeps the value and goes to the next row, and Esc drops it, both to looks.new-frit.

| Key | Shown as | What it does |
|---|---|---|
| q | - | Types the letter q. |
| Esc | cancel | Discards the text you entered and goes back. |
| Tab | - | Unavailable while typing. |
| Shift-Tab | - | Unavailable while typing. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| Enter | keep | Keeps the value and goes to the next row. |
| Backspace | delete | Deletes the character before the cursor. |
| any letter | type | Types the letter. |
| Up, Down, Home, End, PgUp, PgDn | - | Unavailable while typing. [Enter] accepts the value and moves to the next row. [Esc] discards the edit. |
| Ctrl-Z | - | Unavailable while typing. Press [Esc] to discard the text you entered. |
| Ctrl-Y | - | Unavailable while typing. |
| F1 | - | Unavailable while typing. |
| Ctrl-F | - | Unavailable while you type a value, or in Find. |

## `looks.new-frit.list`

The list box under a role, with the active fonts that can fill it.

**Open it:** Enter on a role's field of the form.

**Leave it:** Enter picks and Esc closes, both to looks.new-frit.

| Key | Shown as | What it does |
|---|---|---|
| Up | move | Moves to the item above. |
| Down | move | Moves to the item below. |
| Home | first | Goes to the first item. |
| End | last | Goes to the last item. |
| PgUp | page up | Moves up by a page. |
| PgDn | page down | Moves down by a page. |
| Enter | pick | Keeps the highlighted choice as one change and closes the list box. On Other…, lets you type a value instead. |
| Esc | back | Closes the list without making a selection. |
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Shift-Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| . | More | Opens a menu of actions that do not fit on the action bar. Unavailable when all actions fit. |
| Click on a choice | - | Picks the choice. A click on the choice already picked keeps it, as [Enter] does. |
| Ctrl-F, ? | Search | Opens the search row on the list box's choices, which filters them as you type. [Enter] there picks the highlighted choice, and [Esc] closes the search and keeps the list box open. |
| Ctrl-Z | Undo | Undoes the last change and identifies it without closing the current view. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it without closing the current view. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |
| Ctrl-S | - | Opens Save's review, as [Ctrl+S] on a tab does. What is open here stays open, and [Esc] in the review comes back to it. |
| Alt-F | - | Opens the File menu over what is open here. |
| Alt-A | - | Opens the Actions menu over what is open here. |
| Alt-N, Alt-E, Alt-L, Alt-O, Alt-S, Alt-H | - | Opens the tab whose letter is underlined: Fonts, Effects, Looks, Flow, Settings or Help. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Alt-P | - | Opens the Problems screen over what is open here, as File › Problems does. |
| Click on a menu's name | - | Opens that menu over what is open here. |
| Click on a tab's name | - | Goes to that tab. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Click on the top row's counts | - | A click on the problems count opens the Problems screen over what is open here. A click on the count not saved opens Show changes there. |

## `looks.font-set-name`

A font set's name being typed: for a copy of the highlighted font set, or for a font set of your own renamed. The list stays at the left, and the right shows the name, the font set it copies or, for a rename, the looks that follow the new name.

**Open it:** C or F2 on a font set.

**Leave it:** Enter makes the change as one change and goes to looks; a refused name stays typed and the message line says why; Esc to looks, and nothing changes.

| Key | Shown as | What it does |
|---|---|---|
| q | - | Types the letter q. |
| Esc | cancel | Discards the text you entered and goes back. |
| Tab | - | Unavailable while typing. |
| Shift-Tab | - | Unavailable while typing. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| Enter | keep | Keeps the value you typed. |
| Backspace | delete | Deletes the character before the cursor. |
| any letter | type | Types the letter. |
| Ctrl-Z | - | Unavailable while typing. Press [Esc] to discard the text you entered. |
| Ctrl-Y | - | Unavailable while typing. |
| F1 | - | Unavailable while typing. |
| Ctrl-F | - | Unavailable while you type a value, or in Find. |
| Ctrl-S | - | Opens Save's review, as [Ctrl+S] on a tab does. What is open here stays open, and [Esc] in the review comes back to it. |

## `fonts`

The Fonts tab: a line of filters, then the fonts that can fill a look's text role, one line for each family with its state in one word, the monospaced families first; the filter's choice File types shows instead the fonts found on this system as a tree of bitmap or outline, the class, the family and its styles, each font with its active mark and trust mark, then below a divider Active fonts, every font the configuration presents to vtium by family and style, each with where its activation comes from; a preview of the highlighted font under the list.

**Open it:** Tab from help, Shift-Tab from effects; 1 from any tab with nothing open.

**Leave it:** Tab to effects, Shift-Tab to help; a digit to another tab.

| Key | Shown as | What it does |
|---|---|---|
| Space | activate | On a family, activates every file of the family that passes the trust rule, as one change. Where all those files are active, deactivates them as one change. On a style, activates the style's file, or deactivates the file where it is active. A deactivation asks first when a look uses the font. On a family or a style of your own, asks whether to install each of its files that is not a system font yet. The install also activates those files, as one change. Under Active fonts, deactivates the style or the family in the same way, as one change, so the style or family leaves the list. On bitmap or outline, on a class and on Active fonts itself, does nothing. A whole group is too wide to activate, and the action bar does not offer [Space] there. On a font built into vtium, changes nothing and says that the font cannot be turned off. The action bar offers [Space] there as Why. |
| A | Activate needed fonts | Activates, as one change, the fonts that the configuration uses and that are installed and trusted but not active. Undo takes the change back, and Save makes it real. Says what it activated. |
| Ctrl-F, ? | Search | Opens the search row on this screen's list, which filters the list as you type. [Ctrl+F] again, in the search row, opens Find over every tab with what you typed. |
| Enter | open | On the filter line, shows the filters as a list. On a family among the fonts for text, opens the family's card. The card shows a sample, the family's styles, its state in one sentence, the looks that use it, and [u] Use in a look. Among the file types, on bitmap or outline, a class, a family or Active fonts, opens the group to show what is in it. Where the group is open, closes it. On a style or another font, opens its detail: its files, what it covers, its sizes, its trust mark and the looks that use it. On Activate needed fonts, activates them as [A] does. |
| Right | open | Opens the highlighted bitmap or outline, class, family or Active fonts, and on an open one moves to its first row. |
| Left | close | Closes the highlighted bitmap or outline, class, family or Active fonts, where that group is open. Otherwise closes the group that holds the highlighted row, and moves to that group. |
| Ctrl-S | Save | Opens Save's review of what Save changes in /etc/vtium/vtium.conf. [Ctrl+S] there saves. |
| Ctrl-R | - | Opens History from any screen but History's own, in File's menu: the snapshots of /etc/vtium/vtium.conf that saves replaced, newest first. [Esc] closes the list and the menu. |
| Ctrl-Z | Undo | Undoes the last change and identifies it, or reports that there is nothing to undo. |
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| a | Add to set | On an active family or style, asks which font set to add the font to: one that exists or a new one. Then asks which role the font fills, from the roles that the font fits and always the text font. Then opens that font set's form in the Looks tab at that role, with the font chosen. vtium-config copies a font set that ships with vtium first. On bitmap or outline, a class or Active fonts itself, says that [a] acts on a family or a style. On a font that is not active, says to activate the font first. Shows on the bar only where [a] adds a font. |
| Esc | - | Closes the highlighted bitmap or outline, class, family or Active fonts, where that group is open. Otherwise closes the group that holds the highlighted row, and moves to that group, as [Left] does. |
| Tab | next tab | Moves to the next tab. |
| Shift-Tab | tab before | Moves to the tab before. |
| 2 | go to tab | Opens the Effects tab. |
| 3 | go to tab | Opens the Looks tab. |
| 4 | go to tab | Opens the Flow tab. |
| 5 | go to tab | Opens the Settings tab. |
| 6 | go to tab | Opens the Help tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| o | - | Unavailable here. |
| action bar | - | Shows a button for each action here, its key in brackets. Where the buttons do not fit, the bar leaves out the lowest first, and ends with [.] More. |
| . | More | Opens a menu of actions that do not fit on the action bar. Unavailable when all actions fit. |
| Up | move | Moves to the item above. |
| Down | move | Moves to the item below. |
| Home | first | Goes to the first item. |
| End | last | Goes to the last item. |
| PgUp | page up | Moves up by a page. |
| PgDn | page down | Moves down by a page. |
| p | preview | Switches the preview between the sample characters and the picture of the console. In a terminal that does not support images, says that the terminal cannot show the picture. |
| n | - | Unavailable here. Make new font sets in the Looks tab. |
| r | - | Unavailable here. Remove font sets in the Looks tab. |
| F5 | read fonts | Reads the font folders again, so a font installed or removed since vtium-config started shows in the list. The font helper describes only the new and changed font files. |
| Alt-F | File | Opens the File menu for managing configuration files. |
| Alt-A | Actions | Opens the Actions menu, which holds what acts at once on this machine or on the console. |
| Alt-N, Alt-E, Alt-L, Alt-O, Alt-S, Alt-H | go to tab | Opens the tab whose letter is underlined: Fonts, Effects, Looks, Flow, Settings or Help. |
| F10 | Menu | Opens the menu bar on the File menu. |
| Click on a menu's name | - | Opens that menu. |
| Click on a tab's name | - | Goes to that tab. |
| Click on a row of a list | - | Highlights the row. A click on the highlighted row opens it, as [Enter] does. |
| Click on a button of the action bar | - | Does what the button's key does. |
| Alt-P | Problems | Opens the Problems screen, as File › Problems does: every problem the check finds, with its place and its whole text. |
| Click on the top row's counts | - | A click on the problems count opens the Problems screen, and a click on the count not saved opens Show changes. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it, or reports that there is nothing to redo. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |

## `fonts.filter`

The shared list of the Fonts tab's filters: bitmap or outline, monospaced or not, each script, and well-known groups such as Nerd Fonts and color emoji.

**Open it:** Enter on the filter line.

**Leave it:** Enter picks a filter and Esc closes, both to fonts.

| Key | Shown as | What it does |
|---|---|---|
| Up | move | Moves to the item above. |
| Down | move | Moves to the item below. |
| Home | first | Goes to the first item. |
| End | last | Goes to the last item. |
| PgUp | page up | Moves up by a page. |
| PgDn | page down | Moves down by a page. |
| Enter | pick | Keeps the highlighted choice as one change and closes the list box. On Other…, lets you type a value instead. |
| Esc | back | Closes the list without making a selection. |
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Shift-Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| . | More | Opens a menu of actions that do not fit on the action bar. Unavailable when all actions fit. |
| Ctrl-Z | Undo | Undoes the last change and identifies it without closing the current view. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it without closing the current view. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |
| Ctrl-F, ? | Find | Opens Find above what is open here, which offers no search of its own. [Esc] from Find comes back here, and [Enter] on a match closes what is open and goes to the item. |
| Ctrl-S | - | Opens Save's review, as [Ctrl+S] on a tab does. What is open here stays open, and [Esc] in the review comes back to it. |
| Alt-F | - | Opens the File menu over what is open here. |
| Alt-A | - | Opens the Actions menu over what is open here. |
| Alt-N, Alt-E, Alt-L, Alt-O, Alt-S, Alt-H | - | Opens the tab whose letter is underlined: Fonts, Effects, Looks, Flow, Settings or Help. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Alt-P | - | Opens the Problems screen over what is open here, as File › Problems does. |
| Click on a menu's name | - | Opens that menu over what is open here. |
| Click on a tab's name | - | Goes to that tab. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Click on the top row's counts | - | A click on the problems count opens the Problems screen over what is open here. A click on the count not saved opens Show changes there. |

## `fonts.add-to-set`

The question of Add to a font set: a list box of the font sets, New font set first, then a list box of the roles the font fits, the text font always among them. The facts at the right name the font, and for a proportional font chosen for the text font, say that its text looks uneven. The list of font sets offers its search where it has more choices than it shows at once.

**Open it:** A on an active family or style.

**Leave it:** Enter on a font set lists the roles; Enter on a role opens that font set's form in the Looks tab at that role, with the font chosen (looks.new-frit); Esc to fonts, and nothing changes.

| Key | Shown as | What it does |
|---|---|---|
| Up | move | Moves to the item above. |
| Down | move | Moves to the item below. |
| Home | first | Goes to the first item. |
| End | last | Goes to the last item. |
| PgUp | page up | Moves up by a page. |
| PgDn | page down | Moves down by a page. |
| Enter | pick | Keeps the highlighted choice as one change and closes the list box. On Other…, lets you type a value instead. |
| Esc | back | Closes the list without making a selection. |
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Shift-Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| . | More | Opens a menu of actions that do not fit on the action bar. Unavailable when all actions fit. |
| Click on a choice | - | Picks the choice. A click on the choice already picked keeps it, as [Enter] does. |
| Ctrl-F, ? | Search | Opens the search row on the list box's choices, which filters them as you type. [Enter] there picks the highlighted choice, and [Esc] closes the search and keeps the list box open. |
| Ctrl-Z | Undo | Undoes the last change and identifies it without closing the current view. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it without closing the current view. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |
| Ctrl-S | - | Opens Save's review, as [Ctrl+S] on a tab does. What is open here stays open, and [Esc] in the review comes back to it. |
| Alt-F | - | Opens the File menu over what is open here. |
| Alt-A | - | Opens the Actions menu over what is open here. |
| Alt-N, Alt-E, Alt-L, Alt-O, Alt-S, Alt-H | - | Opens the tab whose letter is underlined: Fonts, Effects, Looks, Flow, Settings or Help. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Alt-P | - | Opens the Problems screen over what is open here, as File › Problems does. |
| Click on a menu's name | - | Opens that menu over what is open here. |
| Click on a tab's name | - | Goes to that tab. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Click on the top row's counts | - | A click on the problems count opens the Problems screen over what is open here. A click on the count not saved opens Show changes there. |

## `fonts.font`

A font's detail, read-only: its family and files, what it covers, its sizes, its trust mark and the check it fails, the looks that use it, and a duplicate mark.

**Open it:** Enter on a style or another font.

**Leave it:** Esc to fonts; Enter on a font from your own folders asks any.question.system-font.

| Key | Shown as | What it does |
|---|---|---|
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Esc | back | Goes back, with the same item highlighted. |
| Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Shift-Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| action bar | - | Shows a button for each action here, its key in brackets. Where the buttons do not fit, the bar leaves out the lowest first, and ends with [.] More. |
| . | More | Opens a menu of actions that do not fit on the action bar. Unavailable when all actions fit. |
| Up | scroll | Scrolls the detail up by a line. |
| Down | scroll | Scrolls the detail down by a line. |
| Enter | install and activate | On a font from your own folders, asks whether to install it as a system font and activate it. The question shows what the install copies where. |
| Ctrl-Z | Undo | Undoes the last change and identifies it without closing the current view. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it without closing the current view. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |
| Ctrl-F, ? | Find | Opens Find above what is open here, which offers no search of its own. [Esc] from Find comes back here, and [Enter] on a match closes what is open and goes to the item. |
| Ctrl-S | - | Opens Save's review, as [Ctrl+S] on a tab does. What is open here stays open, and [Esc] in the review comes back to it. |
| Alt-F | - | Opens the File menu over what is open here. |
| Alt-A | - | Opens the Actions menu over what is open here. |
| Alt-N, Alt-E, Alt-L, Alt-O, Alt-S, Alt-H | - | Opens the tab whose letter is underlined: Fonts, Effects, Looks, Flow, Settings or Help. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Alt-P | - | Opens the Problems screen over what is open here, as File › Problems does. |
| Click on a menu's name | - | Opens that menu over what is open here. |
| Click on a tab's name | - | Goes to that tab. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Click on the top row's counts | - | A click on the problems count opens the Problems screen over what is open here. A click on the count not saved opens Show changes there. |

## `fonts.card`

A font's card: the family's name, its styles, its state in one sentence, the looks that use it, and a sample of the family under them.

**Open it:** Enter on a family among the fonts for text.

**Leave it:** Esc to fonts; u to fonts.card.looks; f to fonts, among all fonts by file type, with the family highlighted.

| Key | Shown as | What it does |
|---|---|---|
| u | Use in a look | Gives the font to a look. Opens a list of the looks, with the console's look first and highlighted. [Enter] on a look gives it the font, as one change that is not saved. vtium-config uses a font set that holds the font, or makes one, and activates the font's files. For a font in your home folder, asks first whether to install it for everyone when you save. [Esc] closes the list, and nothing changes. |
| f | Files | Shows the family's files among the file types, with the family open and highlighted. There each file shows its path, its size and its trust check. [Space] activates or deactivates a single style, and [Enter] on a font from your own folders offers to install it for everyone. |
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Esc | back | Goes back, with the same item highlighted. |
| Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Shift-Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| action bar | - | Shows a button for each action here, its key in brackets. Where the buttons do not fit, the bar leaves out the lowest first, and ends with [.] More. |
| . | More | Opens a menu of actions that do not fit on the action bar. Unavailable when all actions fit. |
| Ctrl-Z | Undo | Undoes the last change and identifies it without closing the current view. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it without closing the current view. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |
| Ctrl-F, ? | Find | Opens Find above what is open here, which offers no search of its own. [Esc] from Find comes back here, and [Enter] on a match closes what is open and goes to the item. |
| Ctrl-S | - | Opens Save's review, as [Ctrl+S] on a tab does. What is open here stays open, and [Esc] in the review comes back to it. |
| Alt-F | - | Opens the File menu over what is open here. |
| Alt-A | - | Opens the Actions menu over what is open here. |
| Alt-N, Alt-E, Alt-L, Alt-O, Alt-S, Alt-H | - | Opens the tab whose letter is underlined: Fonts, Effects, Looks, Flow, Settings or Help. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Alt-P | - | Opens the Problems screen over what is open here, as File › Problems does. |
| Click on a menu's name | - | Opens that menu over what is open here. |
| Click on a tab's name | - | Goes to that tab. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Click on the top row's counts | - | A click on the problems count opens the Problems screen over what is open here. A click on the count not saved opens Show changes there. |

## `fonts.card.looks`

The list box of the looks under a font's card, the console's look first and marked this console.

**Open it:** U on a font's card.

**Leave it:** Enter gives the highlighted look the font and goes back to fonts.card; Esc goes back to fonts.card, and nothing changes.

| Key | Shown as | What it does |
|---|---|---|
| Up | move | Moves to the item above. |
| Down | move | Moves to the item below. |
| Home | first | Goes to the first item. |
| End | last | Goes to the last item. |
| PgUp | page up | Moves up by a page. |
| PgDn | page down | Moves down by a page. |
| Enter | pick | Keeps the highlighted choice as one change and closes the list box. On Other…, lets you type a value instead. |
| Esc | back | Closes the list without making a selection. |
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Shift-Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| . | More | Opens a menu of actions that do not fit on the action bar. Unavailable when all actions fit. |
| Ctrl-Z | Undo | Undoes the last change and identifies it without closing the current view. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it without closing the current view. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |
| Ctrl-F, ? | Find | Opens Find above what is open here, which offers no search of its own. [Esc] from Find comes back here, and [Enter] on a match closes what is open and goes to the item. |
| Ctrl-S | - | Opens Save's review, as [Ctrl+S] on a tab does. What is open here stays open, and [Esc] in the review comes back to it. |
| Alt-F | - | Opens the File menu over what is open here. |
| Alt-A | - | Opens the Actions menu over what is open here. |
| Alt-N, Alt-E, Alt-L, Alt-O, Alt-S, Alt-H | - | Opens the tab whose letter is underlined: Fonts, Effects, Looks, Flow, Settings or Help. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Alt-P | - | Opens the Problems screen over what is open here, as File › Problems does. |
| Click on a menu's name | - | Opens that menu over what is open here. |
| Click on a tab's name | - | Goes to that tab. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Click on the top row's counts | - | A click on the problems count opens the Problems screen over what is open here. A click on the count not saved opens Show changes there. |

## `effects`

The Effects tab: a line of filters, then one list in four groups, with a preview of the console with the highlighted item applied. The vtlooks come first: No filter, then the presets, then the administrator's vtlooks, where one that takes a preset's name marks the preset as hidden. Then come the color maps and the shaders, each with its active mark and trust mark, and last the filters a vtlook can name, each with its layer and whether vtium draws it or plans it.

**Open it:** Tab from fonts, Shift-Tab from looks; 2 from any tab with nothing open.

**Leave it:** Tab to looks, Shift-Tab to fonts; a digit to another tab.

| Key | Shown as | What it does |
|---|---|---|
| Space | activate | On a color map, a shader, a color scheme file or a pointer theme, activates the item, or deactivates the item when it is active. vtium-config activates a pointer theme by its folder, with every file in it. A deactivation asks first when a look uses the item. On the built-in font or a built-in color scheme, does nothing. On a vtlook or a filter line, says why [Space] does nothing there. Shows on the bar only where [Space] acts. |
| Enter | open | On the filter line, shows the filters as a list. On a vtlook, a color map or a shader, opens its detail. |
| Ctrl-F, ? | Search | Opens the search row on this screen's list, which filters the list as you type. [Ctrl+F] again, in the search row, opens Find over every tab with what you typed. |
| Ctrl-S | Save | Opens Save's review of what Save changes in /etc/vtium/vtium.conf. [Ctrl+S] there saves. |
| Ctrl-R | - | Opens History from any screen but History's own, in File's menu: the snapshots of /etc/vtium/vtium.conf that saves replaced, newest first. [Esc] closes the list and the menu. |
| Ctrl-Z | Undo | Undoes the last change and identifies it, or reports that there is nothing to undo. |
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Esc | - | Unavailable here. |
| Tab | next tab | Moves to the next tab. |
| Shift-Tab | tab before | Moves to the tab before. |
| 1 | go to tab | Opens the Fonts tab. |
| 3 | go to tab | Opens the Looks tab. |
| 4 | go to tab | Opens the Flow tab. |
| 5 | go to tab | Opens the Settings tab. |
| 6 | go to tab | Opens the Help tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| o | - | Unavailable here. |
| action bar | - | Shows a button for each action here, its key in brackets. Where the buttons do not fit, the bar leaves out the lowest first, and ends with [.] More. |
| . | More | Opens a menu of actions that do not fit on the action bar. Unavailable when all actions fit. |
| Up | move | Moves to the item above. |
| Down | move | Moves to the item below. |
| Home | first | Goes to the first item. |
| End | last | Goes to the last item. |
| PgUp | page up | Moves up by a page. |
| PgDn | page down | Moves down by a page. |
| Alt-F | File | Opens the File menu for managing configuration files. |
| Alt-A | Actions | Opens the Actions menu, which holds what acts at once on this machine or on the console. |
| Alt-N, Alt-E, Alt-L, Alt-O, Alt-S, Alt-H | go to tab | Opens the tab whose letter is underlined: Fonts, Effects, Looks, Flow, Settings or Help. |
| F10 | Menu | Opens the menu bar on the File menu. |
| Click on a menu's name | - | Opens that menu. |
| Click on a tab's name | - | Goes to that tab. |
| Click on a row of a list | - | Highlights the row. A click on the highlighted row opens it, as [Enter] does. |
| Click on a button of the action bar | - | Does what the button's key does. |
| Alt-P | Problems | Opens the Problems screen, as File › Problems does: every problem the check finds, with its place and its whole text. |
| Click on the top row's counts | - | A click on the problems count opens the Problems screen, and a click on the count not saved opens Show changes. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it, or reports that there is nothing to redo. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |

## `effects.filter`

The shared list of the Effects tab's filters, each of which shows one group of the list or all four: vtlooks, color maps, shaders or filters.

**Open it:** Enter on the filter line.

**Leave it:** Enter picks a filter and Esc closes, both to effects.

| Key | Shown as | What it does |
|---|---|---|
| Up | move | Moves to the item above. |
| Down | move | Moves to the item below. |
| Home | first | Goes to the first item. |
| End | last | Goes to the last item. |
| PgUp | page up | Moves up by a page. |
| PgDn | page down | Moves down by a page. |
| Enter | pick | Keeps the highlighted choice as one change and closes the list box. On Other…, lets you type a value instead. |
| Esc | back | Closes the list without making a selection. |
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Shift-Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| . | More | Opens a menu of actions that do not fit on the action bar. Unavailable when all actions fit. |
| Ctrl-Z | Undo | Undoes the last change and identifies it without closing the current view. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it without closing the current view. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |
| Ctrl-F, ? | Find | Opens Find above what is open here, which offers no search of its own. [Esc] from Find comes back here, and [Enter] on a match closes what is open and goes to the item. |
| Ctrl-S | - | Opens Save's review, as [Ctrl+S] on a tab does. What is open here stays open, and [Esc] in the review comes back to it. |
| Alt-F | - | Opens the File menu over what is open here. |
| Alt-A | - | Opens the Actions menu over what is open here. |
| Alt-N, Alt-E, Alt-L, Alt-O, Alt-S, Alt-H | - | Opens the tab whose letter is underlined: Fonts, Effects, Looks, Flow, Settings or Help. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Alt-P | - | Opens the Problems screen over what is open here, as File › Problems does. |
| Click on a menu's name | - | Opens that menu over what is open here. |
| Click on a tab's name | - | Goes to that tab. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Click on the top row's counts | - | A click on the problems count opens the Problems screen over what is open here. A click on the count not saved opens Show changes there. |

## `effects.effect`

A vtlook's, a color map's, a shader's or a filter's detail, read-only. A vtlook's shows its file, or built in for No filter, whether it reads or the first error, its filters with their settings, and the color maps and shaders it names, each marked active or not. A color map's or a shader's shows its file, whether it is active, and its trust mark and the check it fails, and the looks that use it. A filter's shows its layer, what it does, whether vtium draws it or plans it, its settings, and the vtlooks that name it.

**Open it:** Enter on a vtlook, a color map, a shader or a filter.

**Leave it:** Esc to effects.

| Key | Shown as | What it does |
|---|---|---|
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Esc | back | Goes back, with the same item highlighted. |
| Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Shift-Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| action bar | - | Shows a button for each action here, its key in brackets. Where the buttons do not fit, the bar leaves out the lowest first, and ends with [.] More. |
| . | More | Opens a menu of actions that do not fit on the action bar. Unavailable when all actions fit. |
| Up | scroll | Scrolls the detail up by a line. |
| Down | scroll | Scrolls the detail down by a line. |
| Ctrl-Z | Undo | Undoes the last change and identifies it without closing the current view. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it without closing the current view. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |
| Ctrl-F, ? | Find | Opens Find above what is open here, which offers no search of its own. [Esc] from Find comes back here, and [Enter] on a match closes what is open and goes to the item. |
| Ctrl-S | - | Opens Save's review, as [Ctrl+S] on a tab does. What is open here stays open, and [Esc] in the review comes back to it. |
| Alt-F | - | Opens the File menu over what is open here. |
| Alt-A | - | Opens the Actions menu over what is open here. |
| Alt-N, Alt-E, Alt-L, Alt-O, Alt-S, Alt-H | - | Opens the tab whose letter is underlined: Fonts, Effects, Looks, Flow, Settings or Help. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Alt-P | - | Opens the Problems screen over what is open here, as File › Problems does. |
| Click on a menu's name | - | Opens that menu over what is open here. |
| Click on a tab's name | - | Goes to that tab. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Click on the top row's counts | - | A click on the problems count opens the Problems screen over what is open here. A click on the count not saved opens Show changes there. |

## `settings`

The Settings view: the sections of vtium.conf's keys, as the shared list, then below a divider Changed settings, the keys whose values differ from the configuration as it was loaded.

**Open it:** Tab from the tab before it, Shift-Tab from the tab after it, in the views table's order.

**Leave it:** Tab to the next tab, Shift-Tab to the tab before, in the views table's order.

| Key | Shown as | What it does |
|---|---|---|
| Enter | open | Opens the highlighted section, with its keys in titled groups. On Changed settings, opens the changed keys under their sections' titles, and does nothing while no setting has changed. |
| Ctrl-F, ? | Search | Opens the search row on this screen's list, which filters the list as you type. [Ctrl+F] again, in the search row, opens Find over every tab with what you typed. |
| Ctrl-S | Save | Opens Save's review of what Save changes in /etc/vtium/vtium.conf. [Ctrl+S] there saves. |
| Ctrl-R | - | Opens History from any screen but History's own, in File's menu: the snapshots of /etc/vtium/vtium.conf that saves replaced, newest first. [Esc] closes the list and the menu. |
| Ctrl-Z | Undo | Undoes the last change and identifies it, or reports that there is nothing to undo. |
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Esc | - | Unavailable here. |
| Tab | next tab | Moves to the next tab. |
| Shift-Tab | tab before | Moves to the tab before. |
| 1 | go to tab | Opens the Fonts tab. |
| 2 | go to tab | Opens the Effects tab. |
| 3 | go to tab | Opens the Looks tab. |
| 4 | go to tab | Opens the Flow tab. |
| 6 | go to tab | Opens the Help tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| o | - | Unavailable here. |
| action bar | - | Shows a button for each action here, its key in brackets. Where the buttons do not fit, the bar leaves out the lowest first, and ends with [.] More. |
| . | More | Opens a menu of actions that do not fit on the action bar. Unavailable when all actions fit. |
| Up | move | Moves to the item above. |
| Down | move | Moves to the item below. |
| Home | first | Goes to the first item. |
| End | last | Goes to the last item. |
| PgUp | page up | Moves up by a page. |
| PgDn | page down | Moves down by a page. |
| Alt-F | File | Opens the File menu for managing configuration files. |
| Alt-A | Actions | Opens the Actions menu, which holds what acts at once on this machine or on the console. |
| Alt-N, Alt-E, Alt-L, Alt-O, Alt-S, Alt-H | go to tab | Opens the tab whose letter is underlined: Fonts, Effects, Looks, Flow, Settings or Help. |
| F10 | Menu | Opens the menu bar on the File menu. |
| Click on a menu's name | - | Opens that menu. |
| Click on a tab's name | - | Goes to that tab. |
| Click on a row of a list | - | Highlights the row. A click on the highlighted row opens it, as [Enter] does. |
| Click on a button of the action bar | - | Does what the button's key does. |
| Alt-P | Problems | Opens the Problems screen, as File › Problems does: every problem the check finds, with its place and its whole text. |
| Click on the top row's counts | - | A click on the problems count opens the Problems screen, and a click on the count not saved opens Show changes. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it, or reports that there is nothing to redo. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |

## `settings.section`

One section: its groups as headed blocks, with their keys beneath. In Changed settings, each changed key under its section's title, with the value it had when the configuration was loaded and its value now.

**Open it:** Enter on a section, or on Changed settings while a setting has changed.

**Leave it:** Esc to settings.

| Key | Shown as | What it does |
|---|---|---|
| Enter | change | Lets you type the highlighted key's value, or shows its allowed values as a list. |
| f | Fix | Plays the fix of the problem that the highlighted key's row shows. The fix comes from the same fixes table as the Problems screen. The fix goes to the key and says what to do there. Shows only while the key has a value that vtium cannot take. |
| Ctrl-F, ? | Search | Opens the search row on what is open, which filters its lines as you type. [Ctrl+F] again, in the search row, opens Find over every tab with what you typed. |
| F1 | About this key | Opens the highlighted key's whole help, with its default and its value now. |
| Esc | back | Returns to the section list. Each change goes into the draft as soon as you make it. |
| Ctrl-Z | Undo | Undoes the last change and identifies it without closing the current view. |
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Shift-Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| Enter | - | Shows the key's allowed values as a list to pick from, with the highlight on the value the key has now. |
| action bar | - | Shows a button for each action here, its key in brackets. Where the buttons do not fit, the bar leaves out the lowest first, and ends with [.] More. |
| . | More | Opens a menu of actions that do not fit on the action bar. Unavailable when all actions fit. |
| Up | move | Moves to the key above. |
| Down | move | Moves to the key below. |
| Home | first | Goes to the first key of the section. |
| End | last | Goes to the last key of the section. |
| PgUp | page up | Moves up by a page. |
| PgDn | page down | Moves down by a page. |
| Click on a row of a list | - | Highlights the key. A click on the highlighted key acts as [Enter] does. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it without closing the current view. |
| Ctrl-S | - | Opens Save's review, as [Ctrl+S] on a tab does. What is open here stays open, and [Esc] in the review comes back to it. |
| Alt-F | - | Opens the File menu over what is open here. |
| Alt-A | - | Opens the Actions menu over what is open here. |
| Alt-N, Alt-E, Alt-L, Alt-O, Alt-S, Alt-H | - | Opens the tab whose letter is underlined: Fonts, Effects, Looks, Flow, Settings or Help. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Alt-P | - | Opens the Problems screen over what is open here, as File › Problems does. |
| Click on a menu's name | - | Opens that menu over what is open here. |
| Click on a tab's name | - | Goes to that tab. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Click on the top row's counts | - | A click on the problems count opens the Problems screen over what is open here. A click on the count not saved opens Show changes there. |

## `settings.section.typing`

A key's value being typed.

**Open it:** Enter on a key whose value is typed.

**Leave it:** Enter keeps it and Esc drops it, both to settings.section.

| Key | Shown as | What it does |
|---|---|---|
| q | - | Types the letter q. |
| Esc | cancel | Discards the text you entered and goes back. |
| Tab | - | Unavailable while typing. |
| Shift-Tab | - | Unavailable while typing. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| Up, Down | - | Unavailable while typing. |
| Enter | keep | Keeps the value you typed. |
| Backspace | delete | Deletes the character before the cursor. |
| any letter | type | Types the letter. |
| Ctrl-Z | - | Unavailable while typing. Press [Esc] to discard the text you entered. |
| Ctrl-Y | - | Unavailable while typing. |
| F1 | - | Unavailable while typing. |
| Ctrl-F | - | Unavailable while you type a value, or in Find. |

## `settings.section.list`

The list box under a key, with its allowed values.

**Open it:** Enter on a key with a fixed set of values.

**Leave it:** Enter picks and Esc closes, both to settings.section.

| Key | Shown as | What it does |
|---|---|---|
| Up | move | Moves to the item above. |
| Down | move | Moves to the item below. |
| Home | first | Goes to the first item. |
| End | last | Goes to the last item. |
| PgUp | page up | Moves up by a page. |
| PgDn | page down | Moves down by a page. |
| Enter | pick | Keeps the highlighted choice as one change and closes the list box. On Other…, lets you type a value instead. |
| Esc | back | Closes the list without making a selection. |
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Shift-Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| . | More | Opens a menu of actions that do not fit on the action bar. Unavailable when all actions fit. |
| Click on a choice | - | Picks the choice. A click on the choice already picked keeps it, as [Enter] does. |
| Ctrl-F, ? | Search | Opens the search row on the list box's choices, which filters them as you type. [Enter] there picks the highlighted choice, and [Esc] closes the search and keeps the list box open. |
| Ctrl-Z | Undo | Undoes the last change and identifies it without closing the current view. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it without closing the current view. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |
| Ctrl-S | - | Opens Save's review, as [Ctrl+S] on a tab does. What is open here stays open, and [Esc] in the review comes back to it. |
| Alt-F | - | Opens the File menu over what is open here. |
| Alt-A | - | Opens the Actions menu over what is open here. |
| Alt-N, Alt-E, Alt-L, Alt-O, Alt-S, Alt-H | - | Opens the tab whose letter is underlined: Fonts, Effects, Looks, Flow, Settings or Help. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Alt-P | - | Opens the Problems screen over what is open here, as File › Problems does. |
| Click on a menu's name | - | Opens that menu over what is open here. |
| Click on a tab's name | - | Goes to that tab. What is open over this tab stays open, so it shows again when you come back to this tab. |
| Click on the top row's counts | - | A click on the problems count opens the Problems screen over what is open here. A click on the count not saved opens Show changes there. |

## `help`

The Help view: the Help and About pages.

**Open it:** Tab from the tab before it, Shift-Tab from the tab after it, in the views table's order.

**Leave it:** Tab to the next tab, Shift-Tab to the tab before, in the views table's order.

| Key | Shown as | What it does |
|---|---|---|
| Up | scroll | Moves to the topic above. |
| Down | scroll | Moves to the topic below. |
| Ctrl-F, ? | Search | Opens the search row on this screen's list, which filters the list as you type. [Ctrl+F] again, in the search row, opens Find over every tab with what you typed. |
| Ctrl-S | Save | Opens Save's review of what Save changes in /etc/vtium/vtium.conf. [Ctrl+S] there saves. |
| Ctrl-R | - | Opens History from any screen but History's own, in File's menu: the snapshots of /etc/vtium/vtium.conf that saves replaced, newest first. [Esc] closes the list and the menu. |
| Ctrl-Z | Undo | Undoes the last change and identifies it, or reports that there is nothing to undo. |
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Esc | - | Unavailable here. |
| Tab | next tab | Moves to the next tab. |
| Shift-Tab | tab before | Moves to the tab before. |
| 1 | go to tab | Opens the Fonts tab. |
| 2 | go to tab | Opens the Effects tab. |
| 3 | go to tab | Opens the Looks tab. |
| 4 | go to tab | Opens the Flow tab. |
| 5 | go to tab | Opens the Settings tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| s | - | Unavailable here. |
| i | - | Unavailable here. |
| o | - | Unavailable here. |
| action bar | - | Shows a button for each action here, its key in brackets. Where the buttons do not fit, the bar leaves out the lowest first, and ends with [.] More. |
| . | More | Opens a menu of actions that do not fit on the action bar. Unavailable when all actions fit. |
| Help and key line | - | Show, for the place you are in, the keys that act there and what each does. |
| Home | top | Goes to the first topic. |
| End | bottom | Goes to the last topic. |
| PgUp | page up | Scrolls the topic up by a window. |
| PgDn | page down | Scrolls the topic down by a window. |
| Left | Help, About | Switches between the Help and About pages. |
| Right | Help, About | Switches between the Help and About pages. |
| Alt-F | File | Opens the File menu for managing configuration files. |
| Alt-A | Actions | Opens the Actions menu, which holds what acts at once on this machine or on the console. |
| Alt-N, Alt-E, Alt-L, Alt-O, Alt-S, Alt-H | go to tab | Opens the tab whose letter is underlined: Fonts, Effects, Looks, Flow, Settings or Help. |
| F10 | Menu | Opens the menu bar on the File menu. |
| Click on a menu's name | - | Opens that menu. |
| Click on a tab's name | - | Goes to that tab. |
| Click on a row of a list | - | Highlights the row. A click on the highlighted row opens it, as [Enter] does. |
| Click on a button of the action bar | - | Does what the button's key does. |
| Alt-P | Problems | Opens the Problems screen, as File › Problems does: every problem the check finds, with its place and its whole text. |
| Click on the top row's counts | - | A click on the problems count opens the Problems screen, and a click on the count not saved opens Show changes. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it, or reports that there is nothing to redo. |
| F1 | - | Unavailable because the topics are already visible. |

## `any`

What opens over any view: questions, Use's countdown and the screen below the minimum size.

## `any.question.confirm`

A question before an action: Install, Revert, Restore, New, deleting a look, or throwing away the changes of the font set form.

**Open it:** File › Revert to saved…, r on Save's screen for a file changed on disk, r on a look or a font set in looks, or Esc on the font set form once it holds a change.

**Leave it:** Y acts; Esc goes back without acting, and Ctrl-C quits at once; every other key, n included, does nothing.

| Key | Shown as | What it does |
|---|---|---|
| y | yes | Confirms the action and runs it. |
| Esc | cancel | Cancels the question. Nothing changes. |
| Ctrl-C | - | Immediately quits vtium-config without prompting and restores the console font, at a question as on every other screen. The draft retains all changes. |
| q | - | Unavailable until you answer or cancel the prompt. |
| Tab | - | Unavailable until you answer or cancel the prompt. |
| Shift-Tab | - | Unavailable until you answer or cancel the prompt. |
| any other key | - | Unavailable until you answer or cancel the prompt. |
| action bar | - | Shows a button for each action here, its key in brackets. Where the buttons do not fit, the bar leaves out the lowest first, and ends with [.] More. |
| Click | - | Unavailable until you answer or cancel the prompt. |
| Wheel up, Wheel down | - | Unavailable until you answer or cancel the prompt. |

## `any.question.deactivate`

The question before a font, a color map, a shader, a color scheme or a pointer theme that a look uses is deactivated, which lists those looks.

**Open it:** Space on an active font, color map, shader, color scheme or pointer theme that a look uses.

**Leave it:** Y deactivates it; Esc goes back without acting, and Ctrl-C quits at once; every other key does nothing.

| Key | Shown as | What it does |
|---|---|---|
| y | yes | Confirms the action and runs it. |
| Esc | cancel | Cancels the question. Nothing changes. |
| Ctrl-C | - | Immediately quits vtium-config without prompting and restores the console font, at a question as on every other screen. The draft retains all changes. |
| q | - | Unavailable until you answer or cancel the prompt. |
| Tab | - | Unavailable until you answer or cancel the prompt. |
| Shift-Tab | - | Unavailable until you answer or cancel the prompt. |
| any other key | - | Unavailable until you answer or cancel the prompt. |
| action bar | - | Shows a button for each action here, its key in brackets. Where the buttons do not fit, the bar leaves out the lowest first, and ends with [.] More. |

## `any.question.system-font`

The question before fonts from your own folders are installed as system fonts, with what the install copies where: install and activate them, or install them only.

**Open it:** Space on a family or a style of your own in fonts; Enter in the detail of a font from your own folders; Actions › Install as a system font….

**Leave it:** Y installs the fonts and activates them, and i installs them only, each as one change that Save makes real; n answers no and Esc goes back, both without acting, and Ctrl-C quits at once; every other key does nothing.

| Key | Shown as | What it does |
|---|---|---|
| y | install and activate | Installs the fonts as system fonts and activates them, as one change. Save copies the fonts with sudo, and [Ctrl+Z] takes the change back before then. |
| i | install only | Installs the fonts as system fonts and leaves them not active, as one change. Save copies the fonts with sudo, and [Ctrl+Z] takes the change back before then. |
| n | no | Answers no. Nothing changes. |
| Esc | cancel | Cancels the question. Nothing changes. |
| Ctrl-C | - | Immediately quits vtium-config without prompting and restores the console font, at a question as on every other screen. The draft retains all changes. |
| q | - | Unavailable until you answer or cancel the prompt. |
| Tab | - | Unavailable until you answer or cancel the prompt. |
| Shift-Tab | - | Unavailable until you answer or cancel the prompt. |
| any other key | - | Unavailable until you answer or cancel the prompt. |
| action bar | - | Shows a button for each action here, its key in brackets. Where the buttons do not fit, the bar leaves out the lowest first, and ends with [.] More. |

## `any.question.missing-font`

The question before Use of a look whose font set names a font this machine lacks: what is missing and in which font set, then use the look anyway, go to the font set, or cancel.

**Open it:** U on a look in looks or on its card in looks.look, where its font set's own sources name a font this machine lacks.

**Leave it:** Enter goes on as u does, to any.use; f goes to looks.new-frit on the font set, with the highlight on the role that names the font; Esc goes back without acting, and Ctrl-C quits at once; every other key does nothing.

| Key | Shown as | What it does |
|---|---|---|
| Enter | Use anyway | Uses the look anyway, as [u] does with nothing missing. The console draws the look's text from the font set's other fonts, and the font set still names the missing font. |
| f | Go to the font set | Goes to the font set. Its form opens with the highlight on the role that names the missing font. There you pick a font that this machine has. Nothing is used. |
| Esc | cancel | Cancels the question. Nothing changes. |
| Ctrl-C | - | Immediately quits vtium-config without prompting and restores the console font, at a question as on every other screen. The draft retains all changes. |
| q | - | Unavailable until you answer or cancel the prompt. |
| Tab | - | Unavailable until you answer or cancel the prompt. |
| Shift-Tab | - | Unavailable until you answer or cancel the prompt. |
| any other key | - | Unavailable until you answer or cancel the prompt. |
| action bar | - | Shows a button for each action here, its key in brackets. Where the buttons do not fit, the bar leaves out the lowest first, and ends with [.] More. |

## `any.question.window-ops`

"Turn on Text area size set by programs?"

**Open it:** W in looks while allow-window-ops is off.

**Leave it:** Y writes allow-window-ops = on and n and Esc write nothing, all to looks; Ctrl-C quits at once.

| Key | Shown as | What it does |
|---|---|---|
| y | yes | Confirms the action and runs it. |
| n | no | Answers no. Nothing changes. |
| Esc | cancel | Cancels the question. Nothing changes. |
| Ctrl-C | - | Immediately quits vtium-config without prompting and restores the console font, at a question as on every other screen. The draft retains all changes. |
| q | - | Unavailable until you answer or cancel the prompt. |
| Tab | - | Unavailable until you answer or cancel the prompt. |
| Shift-Tab | - | Unavailable until you answer or cancel the prompt. |
| any other key | - | Unavailable until you answer or cancel the prompt. |
| action bar | - | Shows a button for each action here, its key in brackets. Where the buttons do not fit, the bar leaves out the lowest first, and ends with [.] More. |

## `any.question.quit`

The question before vtium-config quits with changes that are not saved, which names each change: save them now, or quit and discard them.

**Open it:** Q, or File › Quit, while changes are not saved.

**Leave it:** S opens any.save and quits once the save has gone through; q drops every change not saved and quits; Esc goes back; Ctrl-C quits at once, and the draft keeps every change.

| Key | Shown as | What it does |
|---|---|---|
| s | Save now | Opens Save's review, and quits vtium-config once the save has gone through and its last screen closes. If you leave Save, vtium-config stays open. |
| q | Quit and discard | Drops every change that is not saved and quits vtium-config. The draft is then the same as the installed vtium.conf, which does not change. |
| Esc | Go back | Goes back to the screen you were on. Nothing changes, and the changes stay not saved. |
| Ctrl-C | - | Immediately quits vtium-config without prompting and restores the console font, at a question as on every other screen. The draft retains all changes. |
| Tab | - | Unavailable until you answer or cancel the prompt. |
| Shift-Tab | - | Unavailable until you answer or cancel the prompt. |
| any other key | - | Unavailable until you answer or cancel the prompt. |
| action bar | - | Shows a button for each action here, its key in brackets. Where the buttons do not fit, the bar leaves out the lowest first, and ends with [.] More. |

## `any.question.anyway`

The one question before Save saves a configuration that the check finds problems in, with their count: Save anyway, with 2 problems?

**Open it:** Ctrl-S on any.save where vtium check-config refuses the file, or the editor of any.editor exits and the check finds problems.

**Leave it:** P opens any.problems.anyway under the question, and Esc there asks the question again; e goes to any.editor, which checks the file again; y saves anyway, through any.save.restart where Save asks it; Esc goes back without saving, and Ctrl-C quits at once; every other key does nothing.

| Key | Shown as | What it does |
|---|---|---|
| p | Problems | Lists each problem that the check finds, under the question. [f] plays the fix of the highlighted problem, where the problem has a fix. [Esc] goes back to the question. |
| e | Edit as text | Opens vtium.conf in your editor. When the editor exits, vtium-config checks the file again. If problems are left, the question asks again with the new count. If no problem is left, the save continues. |
| y | yes | Confirms the action and runs it. |
| Esc | Back | Goes back to the screen you were on. Nothing is saved, and the changes stay not saved. |
| Ctrl-C | - | Immediately quits vtium-config without prompting and restores the console font, at a question as on every other screen. The draft retains all changes. |
| q | - | Unavailable until you answer or cancel the prompt. |
| Tab | - | Unavailable until you answer or cancel the prompt. |
| Shift-Tab | - | Unavailable until you answer or cancel the prompt. |
| any other key | - | Unavailable until you answer or cancel the prompt. |
| action bar | - | Shows a button for each action here, its key in brackets. Where the buttons do not fit, the bar leaves out the lowest first, and ends with [.] More. |

## `any.problems.anyway`

The Problems list that [p] opens under Save anyway's question: every problem the check finds, as the Problems screen lists them, with the question on the message row.

**Open it:** P on any.question.anyway.

**Leave it:** Esc asks the question again; [f], Enter or a click on a problem plays its fix.

| Key | Shown as | What it does |
|---|---|---|
| f | - | Plays the problem's fix from the fixes table. The fix is a macro that goes to the problem's place. Where vtium-config can resolve the problem itself, the fix also makes the change, as one change. Undo takes that change back, and Save makes it real. A fix that only goes to the place says what to do there, and a fix that cannot run says why. On a problem in a file that vtium-config does not edit, [f] shows the whole problem, as [F1] does. Each problem's line names what its fix does after [f], such as [f] Activate the font. So the action bar shows no button of its own for [f]. |
| Enter, Click on a problem | - | Plays the problem's fix, as [f] does. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |
| Esc | Back | Goes back to the question Save anyway, with its count, as it was before [p] opened the list. |
| Up, Down, PgUp, PgDn, Home, End | move | Moves through the problems. |
| Click on a button of the action bar | - | Does what the button's key does. |
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Shift-Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| Ctrl-Z | Undo | Undoes the last change and identifies it without closing the current view. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it without closing the current view. |
| Ctrl-F, ? | Find | Opens Find above what is open here, which offers no search of its own. [Esc] from Find comes back here, and [Enter] on a match closes what is open and goes to the item. |
| Ctrl-S | - | Opens Save's review, as [Ctrl+S] on a tab does. What is open here stays open, and [Esc] in the review comes back to it. |

## `any.use`

Use's wait: vtium's banner on the console asks whether to keep the look that Use tries, and vtium-config waits for the outcome.

**Open it:** U on a look in looks or on its card in looks.look.

**Leave it:** Vtium's outcome returns where Use began: k in the banner keeps the look, and any other key there or the countdown's end takes the change back; Ctrl-C quits at once; every other key does nothing.

| Key | Shown as | What it does |
|---|---|---|
| Esc | - | Does nothing. vtium's banner on the console takes the keys while it asks whether to keep the look that Use tries. |
| any other key | - | Does nothing. vtium's banner on the console takes the keys while it asks whether to keep the look that Use tries. |
| q | - | Does nothing. vtium's banner on the console takes the keys while it asks whether to keep the look that Use tries. |
| Tab | - | Does nothing. vtium's banner on the console takes the keys while it asks whether to keep the look that Use tries. |
| Shift-Tab | - | Does nothing. vtium's banner on the console takes the keys while it asks whether to keep the look that Use tries. |
| Ctrl-C | quit | Quits vtium-config at once without prompting. The trial goes on in vtium's banner, and the draft keeps the look's change. |
| Click or wheel | - | Does nothing. vtium's banner on the console takes the keys while it asks whether to keep the look that Use tries. |

## `any.too-small`

The screen below 80×25, which draws no view.

**Open it:** The terminal shrinks below 80×25, or a tried font or size leaves it so.

**Leave it:** The terminal grows back to the view; q quits or asks the quit question on one row.

| Key | Shown as | What it does |
|---|---|---|
| q | quit | Quits vtium-config. With changes that are not saved, it asks first, as [q] does on a tab. |
| u | put font back | Where vtium-config changed the console's font, puts back the font and size the console had when vtium-config started or last saved. The screen then shows [u] Put the font back. Where vtium-config has not changed the font, says there is nothing to put back. |
| any other key | - | Unavailable here. |
| Esc | - | Unavailable here. |
| Tab | - | Unavailable here. |
| Shift-Tab | - | Unavailable here. |
| Ctrl-C | quit | Restores the console font and size before quitting vtium-config without prompting. The draft retains all changes. |

## `any.about`

The help [F1] opens over a screen: the full text of a line the screen cut to one line or of a message, or every key of the screen.

**Open it:** F1.

**Leave it:** Esc, back where F1 was pressed.

| Key | Shown as | What it does |
|---|---|---|
| F1 | - | Help is already open. |
| Up, Down, PgUp, PgDn, Home, End | move | Scroll the help. |
| Esc | Close | Closes the help, back where you were. |
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| Ctrl-Z | Undo | Undoes the last change and identifies it without closing the current view. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it without closing the current view. |
| Ctrl-F, ? | Find | Opens Find above what is open here, which offers no search of its own. [Esc] from Find comes back here, and [Enter] on a match closes what is open and goes to the item. |
| Ctrl-S | - | Opens Save's review, as [Ctrl+S] on a tab does. What is open here stays open, and [Esc] in the review comes back to it. |

## `any.search`

The search row over a list: the entry after a `?` prompt, and the syntax help at the right.

**Open it:** Ctrl-F or ? on a screen whose node's `search` column names fields.

**Leave it:** Enter to any.filter; Esc, or Backspace on an empty entry, closes it and clears the filter.

| Key | Shown as | What it does |
|---|---|---|
| any letter | type | Enters the character and filters the list to show matching items. |
| Up, Down | move | Move the highlight in the list without moving the cursor out of the input field. |
| Enter | Keep | Keeps the filter and goes back to the list. The row still shows the pattern. |
| Esc | Clear | Closes the search row and clears the filter. |
| Backspace | - | Deletes the character before the cursor. On an empty entry, closes the search row and clears the filter. |
| Tab | - | Unavailable while typing. |
| q | - | Types the letter q. |
| Ctrl-Z | - | Unavailable while typing. Press [Esc] to discard the text you entered. |
| Ctrl-Y | - | Unavailable while typing. |
| F1 | - | Unavailable while typing. |
| Ctrl-F | Find | Opens Find over every tab with what you typed, its matches listed above the search row. [Esc] from Find comes back to the search row. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |

## `any.search.list`

The search row over a list box's choices: the entry after a `?` prompt, and the syntax help at the right.

**Open it:** Ctrl-F or ? in a list box.

**Leave it:** Enter picks the highlighted choice and closes the list box; Esc, or Backspace on an empty entry, closes the search row and keeps the list box open.

| Key | Shown as | What it does |
|---|---|---|
| any letter | type | Enters the character and filters the list to show matching items. |
| Up, Down | move | Move the highlight in the list without moving the cursor out of the input field. |
| Enter | pick | Picks the highlighted choice, as [Enter] in the list box does, and closes the list box. When nothing matches, does nothing. |
| Esc | Close | Closes the search row. The list box stays open, with every choice. |
| Backspace | - | Deletes the character before the cursor. On an empty entry, closes the search row, and the list box stays open. |
| Tab | - | Unavailable while typing. |
| q | - | Types the letter q. |
| Ctrl-Z | - | Unavailable while typing. Press [Esc] to discard the text you entered. |
| Ctrl-Y | - | Unavailable while typing. |
| F1 | - | Unavailable while typing. |
| Ctrl-F | Find | Opens Find over every tab with what you typed, its matches listed above the search row. [Esc] from Find comes back to the search row. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |

## `any.filter`

A list with a filter kept: the list's own keys act on what matches, and the search row shows the pattern.

**Open it:** Enter in any.search; Esc or Enter out of what is open over a list with a kept filter, such as a key's value typed from a filtered section, since the filter waits while something is open over its list.

**Leave it:** Esc clears the filter and goes back to the list; Ctrl-F or ? goes back to any.search.

| Key | Shown as | What it does |
|---|---|---|
| Ctrl-F, ? | Search | Puts the cursor back in the search row's entry. |
| Esc | Clear | Clears the filter and closes the search row. A second [Esc] does what [Esc] does on this screen. |
| Ctrl-Z | Undo | Undoes the last change and identifies it without closing the current view. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it without closing the current view. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |
| Ctrl-S | - | Opens Save's review, as [Ctrl+S] on a tab does. What is open here stays open, and [Esc] in the review comes back to it. |

## `any.find`

Find: the search row with the prompt Find, and the matches from every tab in the rows above it.

**Open it:** Ctrl-F or ? on a screen whose node offers no search of its own, but a question or an entry; over a menu, once the menu closes; Ctrl-F in the search row, with what was typed.

**Leave it:** Enter or a click goes to the item; Esc, or Backspace on an empty entry, closes Find and goes back to what was open.

| Key | Shown as | What it does |
|---|---|---|
| any letter | type | Enters the character and filters the list to show matching items. |
| Up, Down, PgUp, PgDn | Match | Move the highlight through the matches. |
| Enter, Click on a match | Go | Opens the highlighted item in its tab and closes Find. Unavailable when there are no matches. |
| Esc | Close | Closes Find. Nothing moves. |
| Backspace | - | Deletes the character before the cursor. On an empty entry, closes Find. |
| Tab | - | Unavailable while typing. |
| q | - | Types the letter q. |
| Ctrl-Z | - | Unavailable while typing. Press [Esc] to discard the text you entered. |
| Ctrl-Y | - | Unavailable while typing. |
| F1 | - | Unavailable while typing. |
| Ctrl-F | - | Unavailable while you type a value, or in Find. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| Ctrl-S | - | Opens Save's review, as [Ctrl+S] on a tab does. What is open here stays open, and [Esc] in the review comes back to it. |

## `any.menu.file.manage`

Manage configurations: each configuration with its state, the open one marked, with Open, Rename… and Delete….

**Open it:** Enter on Manage configurations….

**Leave it:** Esc to the tab.

| Key | Shown as | What it does |
|---|---|---|
| Up, Down | move | Moves through the configurations. |
| Enter | Open | Opens the highlighted configuration, and keeps the one that was open. |
| F2 | Rename… | Lets you type a new name for the highlighted configuration, as [F2] renames a color scheme. |
| Delete | Delete… | Asks once, and names what is lost. Then deletes the highlighted configuration. /etc does not change. On the open configuration, Delete… is greyed out, with the reason. |
| d | - | Does what [Del] does: asks once, then deletes the highlighted configuration. |
| Esc | Close | Closes the sheet. |
| Click on a row of a list | - | Highlights the row. A click on the highlighted row opens it, as [Enter] does. |
| Click on a button of the action bar | - | Does what the button's key does. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| Ctrl-Z | Undo | Undoes the last change and identifies it without closing the current view. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it without closing the current view. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |
| Ctrl-F, ? | Find | Opens Find above what is open here, which offers no search of its own. [Esc] from Find comes back here, and [Enter] on a match closes what is open and goes to the item. |
| Ctrl-S | - | Opens Save's review, as [Ctrl+S] on a tab does. What is open here stays open, and [Esc] in the review comes back to it. |

## `any.menu.file.manage.typing`

A configuration's new name being typed.

**Open it:** F2 on a configuration.

**Leave it:** Enter keeps the name, and Esc drops it.

| Key | Shown as | What it does |
|---|---|---|
| Esc | cancel | Discards the text you entered and goes back. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| Enter | keep | Keeps the value you typed. |
| Backspace | delete | Deletes the character before the cursor. |
| any letter | type | Types the letter. |
| Ctrl-Z | - | Unavailable while typing. Press [Esc] to discard the text you entered. |
| Ctrl-Y | - | Unavailable while typing. |
| F1 | - | Unavailable while typing. |
| Ctrl-F | - | Unavailable while you type a value, or in Find. |

## `any.history.version`

The sheet of a version chosen from History, with View changes and Use this snapshot.

**Open it:** Enter on a version in History's submenu.

**Leave it:** A loads it and goes back to the tab; v to any.history.view; Esc closes it.

| Key | Shown as | What it does |
|---|---|---|
| v, Click on View changes | View changes | Shows this snapshot against the configuration, read-only, as Show changes does. |
| a, Click on Use this snapshot | Use this snapshot | Loads this snapshot as a single change. Choose Undo to revert it or Save to apply it. |
| Esc | Close | Closes the sheet. Nothing changes. |
| Click on a button of the action bar | - | Does what the button's key does. |
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| Ctrl-Z | Undo | Undoes the last change and identifies it without closing the current view. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it without closing the current view. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |
| Ctrl-F, ? | Find | Opens Find above what is open here, which offers no search of its own. [Esc] from Find comes back here, and [Enter] on a match closes what is open and goes to the item. |
| Ctrl-S | - | Opens Save's review, as [Ctrl+S] on a tab does. What is open here stays open, and [Esc] in the review comes back to it. |

## `any.history.view`

A version against the configuration, read-only, as Show changes shows it.

**Open it:** V on the version's sheet.

**Leave it:** Esc to any.history.version.

| Key | Shown as | What it does |
|---|---|---|
| w, Click on the checked pair | Whole file | Switches between the changes only and the whole file. |
| Up, Down, PgUp, PgDn, Home, End | move | Scrolls the changes. |
| Esc | Back | Goes back to the snapshot's sheet. |
| Click on a button of the action bar | - | Does what the button's key does. |
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| Ctrl-Z | Undo | Undoes the last change and identifies it without closing the current view. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it without closing the current view. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |
| Ctrl-F, ? | Find | Opens Find above what is open here, which offers no search of its own. [Esc] from Find comes back here, and [Enter] on a match closes what is open and goes to the item. |
| Ctrl-S | - | Opens Save's review, as [Ctrl+S] on a tab does. What is open here stays open, and [Esc] in the review comes back to it. |

## `any.menu.file`

The File menu: New, Open, Undo, Redo, Save, Show changes, Problems, Edit as text, Revert to saved, History and Quit, with each item's letter and shortcut.

**Open it:** Alt-F or F10 on a tab with nothing open, or a click on File.

**Leave it:** Esc, F10 or a click outside it closes it; Left and Right go to the Actions menu; Enter or an item's letter chooses an item.

| Key | Shown as | What it does |
|---|---|---|
| Up, Down | move | Moves through the menu's items, past the separators and the items that are greyed out. |
| Left, Right | menus | Opens the menu beside this one. On an item marked ›, [Right] opens its submenu, and [Left] closes it again. |
| Esc | Close | Closes the menu, and the submenu open beside it, such as History's list. |
| Click on a menu item | - | Chooses the item. |
| Click on Show changes | Show changes | Opens Changes not saved: each line the configuration changes from /etc/vtium/vtium.conf, with its line number. [w] there shows the whole file. |
| Click on Revert to saved… | Revert to saved… | Asks first, and counts what is lost. Then throws away the changes since the last save, as one step that [Ctrl+Z] takes back. |
| Click on History | History | Opens History's submenu: the snapshots of /etc/vtium/vtium.conf that saves replaced, newest first. |
| Click outside the menu | - | Closes the menu. |
| Enter | Pick | Chooses the highlighted item. |
| F10 | Menu | Closes the menu bar. |
| n o u d s c p e r h q | - | Chooses the item whose letter is underlined: New, Open, Undo, Redo, Save, Show changes, Problems, Edit as text, Revert to saved, History or Quit. |
| Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Shift-Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| Ctrl-Z | - | Unavailable while a menu is open. Choose File › Undo. |
| Ctrl-Y | - | Unavailable while a menu is open. Choose File › Redo. |
| F1 | - | Unavailable while a menu is open. |
| Ctrl-F, ? | - | Closes the menu and opens Find over the tab. |

## `any.menu.file.open`

Open's submenu: the configurations, the open one marked, and Manage configurations… last.

**Open it:** Right or Enter on Open.

**Leave it:** Left or Esc to any.menu.file; Enter opens the draft chosen and closes the menu.

| Key | Shown as | What it does |
|---|---|---|
| Up, Down | move | Moves through the menu's items, past the separators and the items that are greyed out. |
| Left, Right | menus | Opens the menu beside this one. On an item marked ›, [Right] opens its submenu, and [Left] closes it again. |
| Esc | Close | Closes the menu, and the submenu open beside it, such as History's list. |
| Click on a menu item | - | Chooses the item. |
| Click outside the menu | - | Closes the menu. |
| Enter | Pick | Opens the draft you chose as the configuration, and keeps the one that was open. On Manage configurations…, opens the sheet that renames and deletes them. |
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Shift-Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| Ctrl-Z | - | Unavailable while a menu is open. Choose File › Undo. |
| Ctrl-Y | - | Unavailable while a menu is open. Choose File › Redo. |
| F1 | - | Unavailable while a menu is open. |
| Ctrl-F, ? | - | Closes the menu and opens Find over the tab. |

## `any.menu.file.history`

History's submenu: the versions installed before, newest first.

**Open it:** Right or Enter on History.

**Leave it:** Left or Esc to any.menu.file; Enter loads the version chosen and closes the menu.

| Key | Shown as | What it does |
|---|---|---|
| Up, Down | move | Moves through the menu's items, past the separators and the items that are greyed out. |
| Left, Right | menus | Opens the menu beside this one. On an item marked ›, [Right] opens its submenu, and [Left] closes it again. |
| Esc | Close | Closes the menu, and the submenu open beside it, such as History's list. |
| Click on a menu item | - | Chooses the item. |
| Click outside the menu | - | Closes the menu. |
| Enter | Pick | Opens a sheet for the snapshot that you chose, with View changes and Use this snapshot. |
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Shift-Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| Ctrl-Z | - | Unavailable while a menu is open. Choose File › Undo. |
| Ctrl-Y | - | Unavailable while a menu is open. Choose File › Redo. |
| F1 | - | Unavailable while a menu is open. |
| Ctrl-F, ? | - | Closes the menu and opens Find over the tab. |

## `any.menu.actions`

The Actions menu: Read devices again and Install as a system font, each greyed out with its reason where it cannot run.

**Open it:** Alt-A on a tab with nothing open, or a click on Actions.

**Leave it:** Esc, F10 or a click outside it closes it; Left and Right go to the File menu; Enter or an item's letter chooses an item.

| Key | Shown as | What it does |
|---|---|---|
| Up, Down | move | Moves through the menu's items, past the separators and the items that are greyed out. |
| Left, Right | menus | Opens the menu beside this one. On an item marked ›, [Right] opens its submenu, and [Left] closes it again. |
| Esc | Close | Closes the menu, and the submenu open beside it, such as History's list. |
| Click on a menu item | - | Chooses the item. |
| Click outside the menu | - | Closes the menu. |
| Enter | Pick | Chooses the highlighted item. |
| F10 | Menu | Closes the menu bar. |
| r i | - | Chooses the item whose letter is underlined: Read devices again or Install as a system font. |
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Shift-Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| Ctrl-Z | - | Unavailable while a menu is open. Choose File › Undo. |
| Ctrl-Y | - | Unavailable while a menu is open. Choose File › Redo. |
| F1 | - | Unavailable while a menu is open. |
| Ctrl-F, ? | - | Closes the menu and opens Find over the tab. |

## `any.problems`

The Problems screen: every problem the check finds, with its place, as its tab and item or its line of vtium.conf, and its whole text wrapped to the screen; [f] Fix on each, and "No problems found." where there is none.

**Open it:** File › Problems, Alt-P on a tab with nothing open, or a click on the top row's problems count.

**Leave it:** Esc goes back; [f], Enter or a click on a problem plays its fix.

| Key | Shown as | What it does |
|---|---|---|
| f | - | Plays the problem's fix from the fixes table. The fix is a macro that goes to the problem's place. Where vtium-config can resolve the problem itself, the fix also makes the change, as one change. Undo takes that change back, and Save makes it real. A fix that only goes to the place says what to do there, and a fix that cannot run says why. On a problem in a file that vtium-config does not edit, [f] shows the whole problem, as [F1] does. Each problem's line names what its fix does after [f], such as [f] Activate the font. So the action bar shows no button of its own for [f]. |
| Enter, Click on a problem | - | Plays the problem's fix, as [f] does. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |
| Esc | Close | Closes the screen. |
| Up, Down, PgUp, PgDn, Home, End | move | Moves through the problems. |
| Click on a button of the action bar | - | Does what the button's key does. |
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Shift-Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| Ctrl-Z | Undo | Undoes the last change and identifies it without closing the current view. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it without closing the current view. |
| Ctrl-F, ? | Find | Opens Find above what is open here, which offers no search of its own. [Esc] from Find comes back here, and [Enter] on a match closes what is open and goes to the item. |
| Ctrl-S | - | Opens Save's review, as [Ctrl+S] on a tab does. What is open here stays open, and [Esc] in the review comes back to it. |

## `any.save`

Save's review: the lines of vtium.conf that saving changes, the font sets and active fonts it changes, the problems the check reports, and where the change takes effect.

**Open it:** Ctrl-S on a tab, Ctrl-S on a level or a sheet open over it, File › Save, or Ctrl-S in any.changes.

**Leave it:** Ctrl-S or Enter saves and goes to any.save.done, through any.save.trial where vtium runs on a VT; where the save writes the system's file and vtium runs, or is to start, on a VT, it asks any.save.restart first; where the check refuses the file it asks any.question.anyway first; where a font set lacks a font, the review lists it first and f goes to looks.new-frit on that font set; Esc goes back without saving.

| Key | Shown as | What it does |
|---|---|---|
| Ctrl-S, Enter | Save | Saves. vtium-config checks the configuration. Where the save writes the system's file and vtium runs, vtium-config first asks whether to restart vtium. sudo then asks for your password once, before the save writes /etc/vtium/vtium.conf. Where vtium check-config refuses the file, vtium-config first asks whether to save anyway. Where vtium runs on a VT, the save runs a live trial of the new configuration there before it writes the files. Switch to that VT and press [k] within 10 seconds to keep the configuration. Without [k], that VT goes back and nothing is saved. |
| w | Whole file | Shows the whole file, or only the changes again. |
| Esc | Cancel | Cancels without making changes. |
| f | Go to the font set | Goes to a font set that names a font that this machine lacks: one that the save installs, or one that a look uses. The font set's form opens with the highlight on the role that names the font. Nothing is saved. |
| Up, Down, PgUp, PgDn, Home, End | move | Scrolls the review. |
| Click on a button of the action bar | - | Does what the button's key does. |
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Shift-Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| Ctrl-Z | - | Unavailable during the save review. Press [Esc] to go back, then [Ctrl+Z] to undo. |
| Ctrl-Y | - | Unavailable during the save review. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |
| Ctrl-F, ? | Find | Opens Find above what is open here, which offers no search of its own. [Esc] from Find comes back here, and [Enter] on a match closes what is open and goes to the item. |

## `any.save.restart`

Save's question before sudo: whether to restart vtium so that the new file applies now, with what a yes starts and restarts, what a no leaves for the next start, and the VTs vtium-config enables either way.

**Open it:** Ctrl-S or Enter on any.save, or y on any.question.anyway, where the save writes /etc/vtium/vtium.conf, a font set or a color scheme and vtium runs, or is to start, on a VT.

**Leave it:** Y or n saves and goes to any.save.done, through any.save.trial where vtium runs on a VT; Esc goes back to any.save and saves nothing.

| Key | Shown as | What it does |
|---|---|---|
| y | Restart | Saves. Once Save writes the new file, each vtium that runs and can reload applies the file. vtium starts on the VTs that vtium-config enables. vtium restarts where a changed key waits for a restart, or where the vtium on that VT cannot reload. Sessions do not stop, but each restarted screen loses its scrollback. |
| n | Not now | Saves without starting or restarting vtium. Running instances that support reloading apply the file immediately. Changes that require a restart take effect the next time vtium starts. |
| Esc | Back | Returns to the review without saving. |
| Up, Down, PgUp, PgDn, Home, End | move | Scrolls the review. |
| Click on a button of the action bar | - | Does what the button's key does. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| Ctrl-Z | - | Unavailable here. Press [Esc] to return to the review, then [Ctrl+Z] to undo. |
| Ctrl-Y | - | Unavailable here. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |
| Ctrl-F, ? | Find | Opens Find above what is open here, which offers no search of its own. [Esc] from Find comes back here, and [Enter] on a match closes what is open and goes to the item. |

## `any.save.done`

Save's last screen: what the save did, in vtium-config's words: the file it saved and where vtium now runs with it, that vtium was not restarted, or what failed and what to do; [o] shows everything the save printed.

**Open it:** Every save, once its privileged step ends: Ctrl-S or Enter on any.save, or y or n on any.save.restart, and after any.save.trial once its trial ends.

**Leave it:** Enter or Esc goes back to the screen where Save opened, with the done line on its message row.

| Key | Shown as | What it does |
|---|---|---|
| Enter, Esc | Done | Closes Save's last screen, back where you were, and the message row says what the save did. [o] shows everything the save printed. |
| o | Output | Shows everything the save printed, or the summary alone again. |
| Up, Down, PgUp, PgDn, Home, End | move | Scrolls the review. |
| Click on a button of the action bar | - | Does what the button's key does. |
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Shift-Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| Ctrl-Z | - | Unavailable here. Press [Enter] to go back, then [Ctrl+Z] to undo. |
| Ctrl-Y | - | Unavailable here. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |
| Ctrl-F, ? | Find | Opens Find above what is open here, which offers no search of its own. [Esc] from Find comes back here, and [Enter] on a match closes what is open and goes to the item. |

## `any.save.trial`

Save's trial screen, while the save tries the new configuration on a running vtium before it writes the files: the VT to switch to, then that [k] there keeps the new configuration while vtium's banner counts down, and that [Esc] here ends the trial.

**Open it:** Ctrl-S or Enter on any.save, or y or n on any.save.restart, where the save installs onto a vtium that runs on a VT, which tries the new configuration on one VT first.

**Leave it:** K on the trial's VT keeps the trial, and the save goes on to any.save.done; Esc or Ctrl-C here, another key on the trial's VT, or the end of the count without k ends the trial and goes to any.save.done, which says that nothing was saved.

| Key | Shown as | What it does |
|---|---|---|
| Esc, Ctrl-C | - | While the live trial runs, ends the live trial. The vtium on the live trial's VT goes back to the configuration that it ran before, and nothing is saved. Save's last screen then says so, and your changes stay. Once [k] has kept the live trial, does nothing, and vtium-config waits while the save writes the files. |
| k | - | Unavailable here. On the live trial's VT, [k] keeps the live trial once that VT shows the new configuration. The save then writes the files. Any other key on that VT ends the live trial at once, as the end of its 10 seconds does. |
| any other key | - | Unavailable while the save runs. A key meant for the live trial's VT does nothing here. |

## `any.changes`

Show changes: the configuration's changes against /etc/vtium/vtium.conf as hunks with line numbers, or the whole file.

**Open it:** File › Show changes.

**Leave it:** Esc to the tab; e to any.editor; Ctrl-S to any.save.

| Key | Shown as | What it does |
|---|---|---|
| w, Click on the checked pair | Whole file | Switches between the changes only and the whole file. |
| e | Edit as text | Opens the configuration in your editor and checks it when you return. |
| Ctrl-S | Save | Opens Save's review. |
| Esc | back | Goes back, with the same item highlighted. |
| Up, Down, PgUp, PgDn, Home, End, j, k, g, G, Ctrl-D, Ctrl-U | move | Scrolls, as the file view's keys do. |
| Click on a button of the action bar | - | Does what the button's key does. |
| q | Quit | Quits vtium-config. With changes that are not saved, it asks first: [s] saves them and then quits, [q] drops them and quits, and [Esc] goes back. With nothing unsaved, it quits at once. |
| Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Shift-Tab | - | Unavailable here. Alt and a tab's underlined letter, or a click on a tab's name, goes to that tab. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| Ctrl-Z | Undo | Undoes the last change and identifies it without closing the current view. |
| Ctrl-Y | Redo | Restores the last undone change and identifies it without closing the current view. |
| F1 | Help | Opens help for what is highlighted. The help shows the full text of a line cut to one line, or of a message that ends with (F1). Otherwise lists every key of this screen. |
| Ctrl-F, ? | Find | Opens Find above what is open here, which offers no search of its own. [Esc] from Find comes back here, and [Enter] on a match closes what is open and goes to the item. |

## `any.editor`

Edit as text: your editor runs on a copy of the configuration while the TUI steps aside.

**Open it:** File › Edit as text, e in any.changes, or e on any.question.anyway.

**Leave it:** When the editor exits, vtium-config checks the copy and asks any.question.anyway if it finds problems; from e on that question, it goes on with the save where it finds none, and asks the question again where the editor changed nothing; otherwise it goes back.

## `any.new`

File › New…: the new configuration's name, and where it starts, from what is saved or from vtium's defaults.

**Open it:** File › New…, or n in the File menu.

**Leave it:** Enter makes the configuration and opens it; Esc closes the sheet and makes nothing.

| Key | Shown as | What it does |
|---|---|---|
| Enter | Make | Creates and opens the configuration. If the name is invalid or already in use, the dialog stays open and explains why. |
| Up, Down | Field | Move between the name and the two starting points, and choose the starting point that the highlight lands on. The highlight skips a starting point that is greyed out. |
| Esc | Cancel | Closes the dialog without creating a configuration. |
| any letter | type | On the name, types the character. On a starting point, does nothing. |
| Backspace | - | On the name, deletes the character before the cursor. On a starting point, does nothing. |
| Ctrl-Z | - | Unavailable while typing. Press [Esc] to discard the text you entered. |
| Ctrl-Y | - | Unavailable while typing. |
| Ctrl-C | Quit | Immediately quits vtium-config without prompting and restores the console font. The draft retains all changes. |
| any other key | - | Unavailable while the sheet is open. |
| Ctrl-S | - | Opens Save's review, as [Ctrl+S] on a tab does. What is open here stays open, and [Esc] in the review comes back to it. |
