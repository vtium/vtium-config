//! What the Flow tab says on screen: the page's headings and the words in
//! its boxes, NEW ROUTE's status, the notes under CONFIGURATION, the
//! information screen of a route's display or input, a part's detail with
//! its label and its choices, the box and list of the other inputs, the
//! message line's sentences for what Enter, Space and the keys of the page
//! do, and the longer text F1 opens behind them. The words of the card,
//! the part makers and pickers and the labels are in `edit/words.rs`.
//!
//! Each fact the page shows takes one line, and a key it names for
//! pressing is written in brackets. A sentence that says more than a line
//! holds keeps its full text for F1.
//!
//! The page calls a path of the code a route, and a terminal of the code
//! a display group, as tools/strings/dictionary.tsv names them.
//!
//! References:
//! - ADR-1514 D1 and D2: the words beside the code that shows them, each
//!   a constant or a function whose arguments are named inside its text,
//!   with a comment that says what it is for and where it shows.
//! - ADR-1520 D2 to D4: vtium's terms, the two allowances for labels and
//!   names, and the rules inside a sentence.
//! - crates/AGENTS.md, strings on screen, rules 7 and 8: one line where a
//!   paragraph was, and keys in brackets.
//! - ADR-1403 D7: the page's headings, the words of the parts and of
//!   NEW ROUTE's status, and the part makers' templates.

use crate::parts::Stage;

/// The tab's name on the top row.
pub const FLOW: &str = "Flow";

/// The heading of the page's first section, the paths the configuration
/// holds.
pub const CONFIGURATION: &str = "CONFIGURATION";
/// The heading of the path being built, and the name the messages give it.
pub const NEW_PATH: &str = "NEW ROUTE";
/// The heading of the section that lists the parts a path can take.
pub const PARTS: &str = "PARTS";
/// The heading of a path's column of displays, and of PARTS' displays.
pub const DISPLAYS: &str = "DISPLAYS";
/// The heading of a path's column of display groups, and of PARTS'
/// display groups.
pub const TERMINALS: &str = "DISPLAY GROUPS";
/// The heading of a path's column of inputs, and of PARTS' inputs.
pub const INPUTS: &str = "INPUTS";
/// The heading of PARTS' looks.
pub const LOOKS: &str = "LOOKS";

/// The mark on the rule above NEW ROUTE, while NEW ROUTE stays at the
/// viewer's foot and `n` paths of CONFIGURATION lie whole under it.
pub fn more_paths(n: usize) -> String {
    match n {
        1 => "↓ 1 more route".to_owned(),
        n => format!("↓ {n} more routes"),
    }
}

/// The mark on the rule above NEW ROUTE, while NEW ROUTE stays at the
/// viewer's foot over part of a path or a note of CONFIGURATION, and no
/// path lies whole under it.
pub const MORE_BELOW: &str = "↓ more below";

/// The policy, beside CONFIGURATION's heading.
pub fn policy(policy: &str) -> &'static str {
    match policy {
        "closed" => "policy closed: vtium ignores keyboards that the rules don't identify",
        _ => "policy open: keyboards that the rules don't identify go to the active terminal",
    }
}

/// Under CONFIGURATION's heading while the configuration holds no path.
pub const NO_PATHS: &str =
    "No routes yet. Pick an input device and a display in PARTS, then press [a].";

/// Under CONFIGURATION's heading while the configuration has no rules, so
/// vtium's own default is what it does.
pub const BUILT_IN_DEFAULT: &str =
    "vtium's built-in default: all displays and input devices go to the console.";

/// The rules that belong to no path.
pub fn unfit_rules(n: usize) -> String {
    match n {
        1 => "1 rule is in no route. Press [v] to show the rule in the file.".to_owned(),
        n => format!("{n} rules are in no route. Press [v] to show the rules in the file."),
    }
}

/// The heading of the roaming inputs' row under CONFIGURATION.
pub const ROAMING: &str = "ROAMING";
/// Beside ROAMING's heading: what the roaming inputs do.
pub const ROAMING_ABOUT: &str = "These input devices go to the active terminal.";
/// The stub a path's terminal draws where the roaming inputs join it.
pub const ROAMING_STUB: &str = "roaming inputs";
/// The second line of an input that roams, in PARTS and in a path.
pub const ROAMING_WORD: &str = "roaming";

/// What waits, under CONFIGURATION's paths: `1 keyboard and 2 pointers are
/// in no path yet.`
pub fn waiting(keyboards: usize, pointers: usize, displays: usize) -> String {
    let parts: Vec<String> = [
        (keyboards > 0).then(|| keyboard_count(keyboards)),
        (pointers > 0).then(|| pointer_count(pointers)),
        (displays > 0).then(|| display_count(displays)),
    ]
    .into_iter()
    .flatten()
    .collect();
    let one = keyboards.saturating_add(pointers).saturating_add(displays) == 1;
    let list = match parts.as_slice() {
        [] => return EVERY_DEVICE_PLACED.to_owned(),
        [one] => one.clone(),
        [rest @ .., last] => {
            let rest = rest.join(", ");
            format!("{rest} and {last}")
        }
    };
    if one {
        format!("{list} is in no route yet.")
    } else {
        format!("{list} are in no route yet.")
    }
}

/// How many keyboards wait, in [`waiting`]'s list.
fn keyboard_count(n: usize) -> String {
    match n {
        1 => "1 keyboard".to_owned(),
        n => format!("{n} keyboards"),
    }
}

/// How many pointers wait, in [`waiting`]'s list.
fn pointer_count(n: usize) -> String {
    match n {
        1 => "1 pointer".to_owned(),
        n => format!("{n} pointers"),
    }
}

/// How many displays wait, in [`waiting`]'s list.
fn display_count(n: usize) -> String {
    match n {
        1 => "1 display".to_owned(),
        n => format!("{n} displays"),
    }
}

/// Under CONFIGURATION's paths, in place of [`waiting`]'s list, while
/// every connected device is in a path.
const EVERY_DEVICE_PLACED: &str = "Every connected device is in a route.";

/// Under CONFIGURATION's paths while vtium-config cannot watch for devices
/// that are plugged in.
pub const NO_HOTPLUG: &str =
    "vtium-config cannot watch for new devices. Press [d] to read devices again.";

/// The terminal part whose displays stay off and whose inputs are set
/// aside: its title in a box and in the messages.
pub const NO_TERMINAL: &str = "Nowhere";
/// The second line of Nowhere's box, and its maker's choice.
pub const NO_TERMINAL_DETAIL: &str = "displays off, inputs ignored";
/// The terminal part whose inputs type into the terminal on screen: its
/// title in a box and in the messages.
pub const ACTIVE_TERMINAL: &str = "Active terminal";
/// The second line of Active terminal's box, and its maker's choice.
pub const ACTIVE_DETAIL: &str = "the terminal on screen";
/// The input part that lets no keyboard or mouse reach a terminal: its
/// title in a box and in the input maker.
pub const NO_INPUT: &str = "No input";
/// The second line of No input's box, and its maker's choice.
pub const NO_INPUT_DETAIL: &str = "display only, no keyboard or mouse";
/// The second line of a new terminal's box, and the terminal maker's New
/// terminal… choice.
pub const NEW_TERMINAL_DETAIL: &str = "a terminal of its own";

/// The display part that matches every display: its title in a box and
/// in the display maker.
pub const ANY_DISPLAY: &str = "All displays";
/// The second line of All displays, in its box and its maker's choice.
pub const EVERY_DISPLAY: &str = "every display, connected now or later";
/// The input part that matches every mouse and touchpad: its title.
pub const ANY_POINTER_TITLE: &str = "All mice and touchpads";
/// The second line of All mice and touchpads.
pub const EVERY_POINTER: &str = "mice, touchpads, trackballs";
/// The input part that matches every keyboard: its title.
pub const ANY_KEYBOARD_TITLE: &str = "All keyboards";
/// The second line of All keyboards.
pub const EVERY_KEYBOARD: &str = "every keyboard, connected now or later";
/// The input part that matches every input: its title.
pub const ANY_INPUT_TITLE: &str = "All input devices";
/// The second line of All input devices.
pub const EVERY_INPUT: &str = "keyboards, pointers and every other input";
/// The second line of an input part that matches a type of input.
pub const EVERY_OF_TYPE: &str = "every input of that type";
/// The second line of an input part that matches a port where nothing is
/// connected now.
pub const EVERY_INPUT_ON_PORT: &str = "every input on that port";
/// The second line of a display part that matches by its connector.
pub const BY_CONNECTOR: &str = "by its connector";
/// The second line of a part whose device is not connected now.
pub const NOT_PLUGGED: &str = "not connected";
/// Where a display of the path to Nowhere goes, on its information
/// screen and its box.
pub const TURNED_OFF: &str = "turned off";
/// Where an input of the path to Nowhere goes, on its information screen
/// and its box.
pub const SET_ASIDE: &str = "set aside";
/// The second line of a part that waits in no path.
pub const IN_NO_PATH: &str = "in no route";
/// An empty place's second line in NEW ROUTE.
pub const EMPTY_PLACE: &str = "Choose… [Enter]";
/// An empty place's second line where its box is too narrow for
/// [`EMPTY_PLACE`], so the key keeps its brackets whole.
pub const EMPTY_PLACE_SHORT: &str = "[Enter]";
/// The second line of a look's box, and of its maker's choice.
pub const LOOK: &str = "look";
/// The look part that draws with what vtium.conf sets: its title, and a
/// terminal's second line while it has no look of its own.
pub const DEFAULT_LOOK_PART: &str = "default look";
/// The second line of the default look's box, and of its maker's choice.
pub const DEFAULT_LOOK_DETAIL: &str = "what vtium.conf sets";
/// The second line of a built-in look's choice in the Look maker: a look
/// vtium carries, which needs no `[look NAME]` section.
pub const BUILT_IN_LOOK: &str = "built-in look";

/// The title of the display group's template in PARTS, of NEW ROUTE's
/// display group box, and of its maker's crumb.
pub const DISPLAY_GROUP: &str = "Display group";

/// The second line of a template's box in PARTS.
pub fn template_add(stage: Stage) -> &'static str {
    match stage {
        Stage::Display => "Add display… [Enter]",
        Stage::Terminal => "Add display group… [Enter]",
        Stage::Input => "Add input… [Enter]",
        Stage::Look => "Add look… [Enter]",
    }
}

/// The second line of NEW ROUTE's empty terminal: the name it will take.
pub fn new_terminal_named(name: &str) -> String {
    format!("new: {name}")
}

/// A look on a terminal's second line and on a look's box.
pub fn look_words(look: &str) -> String {
    format!("look {look}")
}

/// A look a terminal names that the draft does not hold.
pub fn missing_look(name: &str) -> String {
    format!("{name} (missing)")
}

/// The VTs of a terminal that runs on every VT, and of a display picked
/// for every VT.
pub const EVERY_VT: &str = "every VT";

/// The VTs a terminal runs on: `VT 3`, `VTs 3 and 4`, `every VT`.
pub fn vt_words(vts: &[u16]) -> String {
    match vts {
        [] => EVERY_VT.to_owned(),
        [one] => format!("VT {one}"),
        [rest @ .., last] => {
            let rest: Vec<String> = rest.iter().map(u16::to_string).collect();
            let rest = rest.join(", ");
            format!("VTs {rest} and {last}")
        }
    }
}

/// A display group as a sentence names it: `the display group desk`.
pub fn terminal(head: &str) -> String {
    let group = head;
    format!("the display group {group}")
}

/// Where a part is, on a box's second line and on the information
/// screen: `in display group desk`. The line is a label, so it leaves out
/// the article and keeps the name inside a narrow box.
pub fn in_terminal(head: &str) -> String {
    let group = head;
    format!("in display group {group}")
}

/// Where an input in the routes of several display groups is, on its box's
/// second line.
pub fn roams_among(n: usize) -> String {
    format!("in {n} display groups")
}

/// The box of the other inputs.
pub fn other_inputs(n: usize) -> String {
    match n {
        1 => "1 other input".to_owned(),
        n => format!("{n} other inputs"),
    }
}

/// The heading of the other inputs' list, which Enter on their box opens.
pub const OTHERS_TITLE: &str = "OTHER INPUTS";
/// Under the other inputs' heading: that no route takes them, and why.
pub const OTHERS_ABOUT: &str = "none goes to a terminal: none is a keyboard or a pointer";
/// The other inputs' list in the breadcrumb, and the place Find gives it.
pub const OTHERS_CRUMB: &str = "other inputs";
/// An other input's rule in their list while no rule catches it.
pub const NO_RULE: &str = "no rule names this input";

/// The rows the other inputs' list leaves out, at its foot.
pub fn more_others(n: usize) -> String {
    format!("… and {n} more")
}

/// The rule that catches one of the other inputs.
pub fn caught_by(rule: usize, selector: &str, target: &str) -> String {
    format!("rule {rule}: {selector} -> {target}")
}

/// A power button, one of the kinds the box of other inputs names under
/// its title.
pub const POWER_BUTTON: &str = "power button";
/// A sleep button, in the box of other inputs.
pub const SLEEP_BUTTON: &str = "sleep button";
/// A power button and a sleep button, which the box of other inputs names
/// as one.
pub const POWER_AND_SLEEP_BUTTONS: &str = "power and sleep buttons";
/// A receiver's Consumer Control or System Control node, in the box of
/// other inputs.
pub const MEDIA_KEYS: &str = "media keys";
/// A headphone or microphone jack, in the box of other inputs.
pub const AUDIO_JACKS: &str = "audio jacks";
/// The PC speaker, in the box of other inputs.
pub const PC_SPEAKER: &str = "PC speaker";
/// A laptop's lid switch, in the box of other inputs.
pub const LID_SWITCH: &str = "lid switch";
/// The video bus's brightness and display keys, in the box of other
/// inputs.
pub const DISPLAY_KEYS: &str = "display keys";

/// An input's port, on its second line: the USB port it is plugged into,
/// as `USB 3.3`.
pub fn usb_port(port: &str) -> String {
    format!("USB {port}")
}

/// An input's port, on its second line, where it is the keyboard
/// controller of a laptop.
pub const BUILT_IN: &str = "built in";

/// The second line of a display part matched by its EDID while the
/// display is connected: its serial number and how it is matched.
pub fn by_edid(serial: &str) -> String {
    format!("{serial} · by EDID")
}

/// The title of a display part matched by its EDID while no display with
/// that serial number is connected.
pub fn display_serial(serial: &str) -> String {
    format!("display {serial}")
}

/// The title of an input part that matches a type of input.
pub fn every_of_type(value: &str) -> String {
    format!("every {value}")
}

/// The title of an input part that matches a port of keyboards alone.
pub fn keyboards_on(port: &str) -> String {
    format!("keyboards on {port}")
}

/// The title of an input part that matches a port of inputs.
pub fn inputs_on(port: &str) -> String {
    format!("inputs on {port}")
}

/// The title of an input part matched by its make and model.
pub fn by_id(name: &str) -> String {
    format!("{name} (by id)")
}

/// The second line of an input part matched by its make and model.
pub fn id_detail(value: &str) -> String {
    format!("id {value}")
}

/// The title of an input part matched by its make and model while no such
/// device is connected.
pub fn devices_with_id(value: &str) -> String {
    format!("devices with id {value}")
}

/// The title of an input part matched by its serial number.
pub fn by_serial(name: &str) -> String {
    format!("{name} (by serial)")
}

/// A device as a sentence names it: `the 8BitDo Keyboard`.
pub fn the_device(name: &str) -> String {
    format!("the {name}")
}

/// The display a message names where no connected display has a key
/// vtium can match it by.
pub const THIS_DISPLAY: &str = "this display";

/// The heading of a display part's detail.
pub const DISPLAY_PART: &str = "DISPLAY PART";
/// The heading of an input part's detail.
pub const INPUT_PART: &str = "INPUT PART";
/// The label's line on a part's detail, and the label's editor.
pub const LABEL_FIELD: &str = "Label";
/// The label's line while the part has no label.
pub const NO_LABEL: &str = "none, [Enter] adds one";
/// What a display's label is for, beside its Label line.
pub const DISPLAY_LABEL_ABOUT: &str = "shown on the display when you identify the displays";
/// What an input's label is for, beside its Label line.
pub const INPUT_LABEL_ABOUT: &str = "shown in vtium-config";
/// The heading over a display part's choices of match.
pub const CHOOSE_DISPLAY: &str = "CHOOSE WHICH DISPLAYS THIS PART MATCHES";
/// The heading over an input part's choices of match.
pub const CHOOSE_INPUT: &str = "CHOOSE WHICH INPUTS THIS PART MATCHES";
/// Under the heading over a part's choices: their order, and the key.
pub const CHOOSE_ABOUT: &str = "from the widest to the narrowest; [Enter] picks one";
/// In place of a part's choices while no device of its kind is connected.
pub const NO_CHOICES: &str = "No narrower match: no device of this kind is connected.";

/// The heading of a path's display's information screen, which is
/// read-only.
pub const DISPLAY: &str = "DISPLAY";
/// The heading of a path's input's information screen, which is
/// read-only.
pub const INPUT: &str = "INPUT";
/// The information screen's line that names the part's match.
pub const MATCHED_BY: &str = "Matched by";
/// The information screen's line that says where the part goes.
pub const WHERE_IT_GOES: &str = "Where it goes";
/// Where a roaming input goes, on its information screen.
pub const ROAMS: &str = "roams: goes to the active terminal";
/// The foot of a route's information screen and of its card: how to change
/// the route.
pub const REVISE_NOTE: &str = "Press [e] to revise this route and change its parts.";
/// The foot of a roaming input's information screen.
pub const REVISE_ROAMING_NOTE: &str =
    "Press [e] to revise the roaming inputs. Press [a] to add them back.";

// Messages: each one line at 80 columns. F1 opens a longer one's text.

/// The message line when Esc finds NEW ROUTE empty.
pub const NOTHING_TO_CLEAR: &str = "Nothing to clear: NEW ROUTE is empty.";
/// The message line once Esc has emptied NEW ROUTE.
pub const NEW_PATH_CLEARED: &str = "Cleared NEW ROUTE.";
/// The message line for Space on an empty place in NEW ROUTE.
pub const EMPTY_SPACE: &str = "This place in NEW ROUTE is empty. Press [Enter] to choose a part.";

/// The message line for Space on a template in PARTS.
pub fn template_space(stage: Stage) -> &'static str {
    match stage {
        Stage::Display => "The Display template adds displays. Press [Enter] to add one.",
        Stage::Terminal => {
            "The Display group template adds display groups. Press [Enter] to add one."
        }
        Stage::Input => "The Input template adds input devices. Press [Enter] to add one.",
        Stage::Look => "The Look template adds looks. Press [Enter] to add one.",
    }
}

/// The message line for No input.
pub const NO_INPUT_ABOUT: &str =
    "No input: no keyboard or mouse reaches the terminal, not even a roaming one.";
/// What F1 opens behind [`NO_INPUT_ABOUT`].
pub const NO_INPUT_MORE: &str = "\u{201c}No input\u{201d} means that no keyboard or mouse reaches the terminal, not even a roaming one. In vtium.conf, vtium-config writes isolated = yes in the section of the display group.";
/// The message line for Nowhere.
pub const NO_TERMINAL_ABOUT: &str =
    "Nowhere: the displays of this route stay off. vtium ignores its input devices.";
/// The message line for Active terminal.
pub const ACTIVE_ABOUT: &str =
    "Active terminal: an input device in this route goes to the terminal on screen.";
/// What F1 opens behind [`ACTIVE_ABOUT`].
pub const ACTIVE_MORE: &str = "\u{201c}Active terminal\u{201d} is the terminal in use. An input device in its route roams. The device goes to the terminal that you switch to.";

/// Enter on a new display group in PARTS.
pub fn new_terminal_about(name: &str) -> String {
    format!("{name} is a new display group. Press [Space] to put it in NEW ROUTE.")
}

/// The message line for Space on the box of other inputs.
pub const OTHERS_CANNOT: &str = "No route takes these inputs. They are not keyboards or pointers.";
/// The message line for Space on a part of a route in CONFIGURATION.
pub const IN_DOCUMENT: &str =
    "This part is in a route of the configuration. Press [e] to revise the route.";
/// The message line for Space on a roaming input in CONFIGURATION.
pub const IN_ROAMING: &str = "This input roams. Press [e] to revise the roaming inputs.";
/// The message line for Space on the new display group that NEW ROUTE
/// holds.
pub const NEW_TERMINAL_SPACE: &str =
    "NEW ROUTE holds the new display group already. Press [Enter] to open its card.";
/// Why NEW ROUTE refuses a display while it goes to Active terminal.
pub const ACTIVE_NO_DISPLAY: &str =
    "Active terminal has no display of its own. Take the displays out first.";
/// What F1 opens behind [`ACTIVE_NO_DISPLAY`].
pub const ACTIVE_NO_DISPLAY_MORE: &str = "\u{201c}Active terminal\u{201d} has no display of its own. At each moment, Active terminal is one of the other terminals. Take the displays out of this route.";
/// Why NEW ROUTE refuses No input while it goes to Active terminal or
/// Nowhere.
pub const NO_INPUT_NEEDS_TERMINAL: &str =
    "No input needs its own display group. Take out Active terminal or Nowhere.";
/// The message line for Enter on the default look, which has no section
/// of its own for the Looks tab to open: where its settings come from and
/// where to change them.
pub const DEFAULT_LOOK_ABOUT: &str =
    "The default look is vtium.conf's top-level settings. Settings changes them.";
/// What Enter on the part of the built-in look `name`, other than the
/// default look, says: vtium carries it, and a section of its name adjusts
/// it.
pub fn built_in_look_about(name: &str) -> String {
    format!("{name} is a built-in look. A [look {name}] section changes it.")
}

/// A display picked on a VT where a route holds it already, in a line, and
/// the full sentence behind it.
pub fn display_taken(display: &str, head: &str, vt: Option<u16>) -> (String, String) {
    let on = vt.map_or_else(|| EVERY_VT.to_owned(), |vt| format!("VT {vt}"));
    let group = terminal(head);
    let held = in_terminal(head);
    (
        format!("{display} is already {held} on {on}: one route for each VT."),
        format!(
            "The display {display} is already in {group} on {on}. A display can be in one route for each VT."
        ),
    )
}

/// A display with no key vtium can match it by.
pub fn display_no_match(display: &str) -> String {
    format!("vtium cannot identify {display}. Pick All displays in its place.")
}

/// The full text behind [`display_no_match`].
pub fn display_no_match_more(display: &str) -> String {
    format!(
        "vtium-config cannot pick the display {display} alone. The display reports no EDID. Without a udev daemon, vtium has no other way to identify the display. To show a terminal on {display}, open the Display template and choose All displays. Then press [Space] on All displays."
    )
}

/// A part taken out of NEW ROUTE.
pub fn piece_out(title: &str) -> String {
    format!("Took {title} out of NEW ROUTE.")
}

/// A special part picked into NEW ROUTE.
pub fn special_picked(title: &str) -> String {
    format!("Picked {title} into NEW ROUTE.")
}

/// The message line once Active terminal is picked into NEW ROUTE.
pub const ACTIVE_PICKED: &str = "NEW ROUTE's input devices will go to the active terminal.";
/// The message line once Active terminal is taken out of NEW ROUTE.
pub const ACTIVE_UNPICKED: &str =
    "NEW ROUTE's input devices will go to a display group of their own.";

/// A display or an input picked into a route to Nowhere.
pub fn picked_aside(title: &str, display: bool) -> String {
    if display {
        format!("Picked {title}. The display will stay off.")
    } else {
        format!("Picked {title}. vtium will set the input device aside.")
    }
}

/// The message line once a look is picked into NEW ROUTE, which had none.
pub fn look_picked(look: &str) -> String {
    format!("NEW ROUTE uses the look {look}.")
}

/// The message line once a look is picked into NEW ROUTE in place of the
/// look `old` it had.
pub fn look_instead(look: &str, old: &str) -> String {
    format!("NEW ROUTE uses the look {look} in place of {old}.")
}

/// The message line once the default look is picked into NEW ROUTE.
pub const LOOK_DEFAULT: &str = "NEW ROUTE uses the default look.";

/// A display or an input picked into NEW ROUTE: what was picked, with All
/// mice and touchpads when it came along with All keyboards, whether it
/// will roam, and what the route needs next. The line is short, and the
/// full sentence is what F1 opens.
pub fn picked(
    title: &str,
    display: bool,
    next: Next,
    pointers: bool,
    roams: bool,
) -> (String, String) {
    let what = match (display, pointers, roams) {
        (true, _, _) => {
            let name = title.trim_start_matches("the ");
            format!("Picked the display {name}.")
        }
        (false, true, true) => {
            format!("Picked {title} and {ANY_POINTER_TITLE} as roaming inputs.")
        }
        (false, false, true) => format!("Picked {title} as a roaming input."),
        (false, true, false) => format!("Picked {title}, with {ANY_POINTER_TITLE}."),
        (false, false, false) => format!("Picked {title}."),
    };
    let (short, long) = match next {
        Next::Display => (
            "Now pick a display.",
            "Now pick a display, or more input devices.",
        ),
        Next::Input => (
            "Now pick an input.",
            "Now pick an input device, or more displays.",
        ),
        Next::Complete => (
            "Press [a] to add.",
            "This route is complete. Press [a] to add the route, or pick more parts.",
        ),
    };
    let roam_long = match (display, roams) {
        (false, true) => " Roaming inputs go to the active terminal.",
        _ => "",
    };
    (
        format!("{what} {short}"),
        format!("{what}{roam_long} {long}"),
    )
}

/// What a route in NEW ROUTE needs next, after a display or an input is
/// picked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Next {
    Display,
    Input,
    Complete,
}

// NEW ROUTE's status, beside its heading.

/// NEW ROUTE's status while it is empty.
pub const PATH_EMPTY: &str = "Pick an input device and a display. Press [a] to add the route.";
/// NEW ROUTE's status while it has inputs and no display.
pub const PATH_NEEDS_DISPLAY: &str = "Add a display to finish this route.";
/// NEW ROUTE's status once it can be added.
pub const PATH_COMPLETE: &str = "This route is complete. Press [a] to add it.";
/// NEW ROUTE's status once it holds displays and a display group and no
/// input.
pub const PATH_COMPLETE_DISPLAYS: &str =
    "Complete, with roaming inputs only. Press [a] to add the route.";
/// NEW ROUTE's status once it holds No input.
pub const KIOSK_COMPLETE: &str =
    "Complete: no input device goes to this terminal. Press [a] to add the route.";
/// NEW ROUTE's status while it goes to Nowhere and holds nothing else.
pub const NONE_EMPTY: &str = "Pick the displays to turn off or the input devices to set aside.";
/// NEW ROUTE's status once its route to Nowhere can be added.
pub const NONE_COMPLETE: &str =
    "Complete: displays off, input devices set aside. Press [a] to add the route.";
/// NEW ROUTE's status once its route to Active terminal can be added.
pub const ACTIVE_COMPLETE: &str =
    "Complete: input devices go to the active terminal. Press [a] to add the route.";
/// NEW ROUTE's status while it goes to Active terminal and holds no input.
pub const ACTIVE_NEEDS_INPUT: &str = "Pick an input device for the active terminal.";

// `p`, which says what the terminal allows.

/// The message line for `p` in a terminal that is not a vtium console.
pub const PREVIEW_NOT_HERE: &str = "No live trial here: this terminal is not a vtium console.";
/// The message line for `p` while vtium-config still asks what the
/// terminal is.
pub const PREVIEW_ASKING: &str = "No live trial yet: this terminal has not answered vtium-config.";
/// NEW ROUTE's status once its route is complete, on a vtium console where
/// `p` starts a live trial of it: `status`, the status that names `a`, and
/// the live trial.
pub fn with_preview(status: &str) -> String {
    format!("{status} Press [p] for a 10 s live trial first.")
}

/// The place Find gives a part: the section of the page it is in.
pub fn place(section: &str) -> String {
    format!("{FLOW} › {section}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use vtium_config_widgets::canvas::cells;

    /// Every message is one line at 80 columns: the frame draws it from
    /// the viewer's second column.
    #[test]
    fn each_message_fits_one_line_at_80_columns() {
        let picked = picked(
            "the AT Translated Set 2 keyboard",
            false,
            Next::Complete,
            false,
            true,
        );
        let taken = display_taken("HDMI-A-1", "console", Some(12));
        for line in [
            NO_PATHS,
            NO_HOTPLUG,
            NOTHING_TO_CLEAR,
            NEW_PATH_CLEARED,
            EMPTY_SPACE,
            NO_INPUT_ABOUT,
            NO_TERMINAL_ABOUT,
            ACTIVE_ABOUT,
            OTHERS_CANNOT,
            IN_DOCUMENT,
            IN_ROAMING,
            NEW_TERMINAL_SPACE,
            ACTIVE_NO_DISPLAY,
            NO_INPUT_NEEDS_TERMINAL,
            DEFAULT_LOOK_ABOUT,
            ACTIVE_PICKED,
            ACTIVE_UNPICKED,
            PREVIEW_NOT_HERE,
            PREVIEW_ASKING,
            template_space(Stage::Terminal),
            &new_terminal_about("terminal-12"),
            &display_no_match("HDMI-A-1"),
            &picked.0,
            &taken.0,
            &unfit_rules(12),
            &built_in_look_about("vt-console"),
        ] {
            assert!(cells(line) <= 79, "{} cells: {line}", cells(line));
        }
    }
}
