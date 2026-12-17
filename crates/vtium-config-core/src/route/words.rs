//! What a route says, on the Flow tab and on the command line: the words
//! of a part's title and its key, NEW ROUTE's status, and the reasons a
//! route cannot be added, which `a` on the Flow tab and `vtium-config
//! route add` both give, since both run [`super::plan::check_add`].
//!
//! References:
//! - ADR-1514 D1 and D2: the words beside the code that shows them, each
//!   a constant or a function whose arguments are named inside its text,
//!   with a comment that says what it is for and where it shows.
//! - ADR-1520 D2 to D4: vtium's terms, the two allowances for labels and
//!   names, and the rules inside a sentence.
//! - The UI spec's rules on every screen, rule 9
//!   (docs/design-notes/vtium-config/ui-spec/every-screen.md): the TUI and
//!   the command say the same words.

use vtium_config_widgets::canvas::fit;

use crate::ui::Message;

/// A name or a value as a message quotes it, cut so the line stays one
/// line at 80 columns.
fn quoted(text: &str) -> String {
    fit(text, 18)
}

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

/// Why NEW ROUTE refuses a display while it goes to Active terminal.
pub const ACTIVE_NO_DISPLAY: &str =
    "Active terminal has no display of its own. Take the displays out first.";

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

/// Why `a` refuses a route whose parts another route holds with another
/// look.
pub fn path_other_look(head: &str) -> String {
    let group = quoted(head);
    format!("These parts have another look in {group}. Press [e] to revise.")
}

/// Why a display in the route to Nowhere cannot join another route.
pub fn display_off(display: &str) -> String {
    let display = quoted(display);
    format!("{display} is off in the route to Nowhere. Revise that route first.")
}

/// Why a display group cannot take the name `name`, taken by another.
pub fn name_taken(name: &str) -> String {
    let name = quoted(name);
    format!("Display group {name} already exists. Choose another name.")
}

/// Why no display group can take the name `name`.
pub fn name_invalid(name: &str) -> String {
    let name = quoted(name);
    format!("{name:?} is not a valid name. Use letters, digits, . _ + or -.")
}

/// Why the card refuses an empty login command.
pub const LOGIN_EMPTY: &str = "The login command is empty. Type the full path of a program.";

/// Why the card refuses a login command that holds `#`.
pub const LOGIN_HASH: &str = "The login command holds #. vtium.conf reads # as a comment.";

/// Why the login program `program` cannot run: not a full path.
pub fn login_not_absolute(program: &str) -> String {
    let program = quoted(program);
    format!("The login program {program} is not a full path. Start the path with /.")
}

/// Why the login program `program` cannot run: it does not exist.
pub fn login_missing(program: &str) -> String {
    let program = quoted(program);
    format!("The login program {program} does not exist on this machine.")
}

/// Why the login program `program` cannot run: not an executable file.
pub fn login_not_runnable(program: &str) -> String {
    let program = quoted(program);
    format!("The login program {program} is not an executable file.")
}

/// The VTs of a terminal that runs on every VT, and of a display picked
/// for every VT.
pub const EVERY_VT: &str = "every VT";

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

// what adding, removing and labelling a route say, on the message line of
// the Flow tab and on the command line

/// What `a` and `route add` say when the roaming inputs are as they
/// were.
pub const SAME_ACTIVE: &str = "These inputs are already set to roam.";

/// What `a` and `route add` say when the route to Nowhere is as it was.
pub const SAME_NONE: &str =
    "These displays are already off and these inputs are already set aside.";

/// What `a` says once it has put the roaming inputs back.
pub const ACTIVE_BACK: &str = "The roaming inputs are in CONFIGURATION.";

/// What `a` says once it has put the route to Nowhere back.
pub const NONE_BACK: &str = "The route to Nowhere is in CONFIGURATION.";

/// What `a` and `route add` say once they added the route of `head`.
pub fn path_added(head: &str) -> String {
    let group = terminal(&quoted(head));
    format!("Added the route of {group}.")
}

/// What `a` and `route add` say when the configuration holds the route
/// already.
pub fn same_path(head: &str) -> String {
    let group = terminal(&quoted(head));
    format!("This route is already assigned to {group}.")
}

/// The parts a removed route held, which then have no display group:
/// `HDMI-A-1 and Left keyboard lose their terminal.`, one sentence, or
/// nothing where the route held no part.
pub fn lose_terminal(parts: &[String]) -> String {
    match parts {
        [] => String::new(),
        [one] => format!("{one} loses its terminal."),
        [rest @ .., last] => {
            let rest = rest.join(", ");
            format!("{rest} and {last} lose their terminal.")
        }
    }
}

/// The question Delete on the Flow tab asks before it removes the route of
/// `head`, which takes the display group out with its rules, with the
/// sentence of [`lose_terminal`] for its parts. It fits the message row
/// at 80 columns for the names of most parts.
pub fn remove_question(head: &str, lost: &str) -> String {
    let group = quoted(head);
    format!("Remove {group}? {lost}")
}

/// What Delete on the Flow tab and `route rm` say once they removed the
/// route of `head`, with the sentence of [`lose_terminal`] for its parts,
/// `lost`, which is empty where the route held no part.
pub fn path_removed(head: &str, lost: &str) -> String {
    let group = terminal(&quoted(head));
    match lost {
        "" => format!("Removed the route of {group}."),
        lost => format!("Removed the route of {group}. {lost}"),
    }
}

// what the live trial of a route says once it ends, on the message line
// of the Flow tab after `p` and from `route use`

/// What `p` and `route use` say once `k` on the console ended the live
/// trial: the route runs in the person's session until they log out, and
/// vtium-config added the route to the draft.
pub const TRIAL_KEPT: &str = "The live trial ended with [k]. The route runs until you log out, and the draft has it as an unsaved change.";

/// What `p` and `route use` say once the live trial ended without `k`.
pub const TRIAL_NOT_KEPT: &str =
    "The live trial ended without [k]. vtium-config did not add the route.";

/// What `p` and `route use` say when no live trial ran, as when sudo
/// refused or no vtium answered.
pub const TRIAL_NOT_RUN: &str = "No live trial ran. vtium-config did not add the route.";

/// What F1 shows behind each line of `p` and `route use` that offers
/// Save first: why the live trial waits for Save.
const TRIAL_INSTALLS_NOTHING: &str = "A live trial installs nothing. The console draws only installed font sets and color schemes, and only active fonts. [Ctrl+S] Save installs and activates them. Then [p] tries the route on the console.";

/// What `p` and `route use` say in place of a live trial when the draft
/// adds or changes the font set `name`: the console reads only installed
/// font sets, so Save installs it first.
pub fn trial_after_save_font_set(name: &str) -> Message {
    Message {
        line: format!("[Ctrl+S] Save installs the font set {name}. Then [p] tries the route."),
        more: Some(TRIAL_INSTALLS_NOTHING.to_owned()),
    }
}

/// What `p` and `route use` say in place of a live trial when the draft
/// adds or changes the color scheme `name`: the console reads only
/// installed color schemes, so Save installs it first.
pub fn trial_after_save_scheme(name: &str) -> Message {
    Message {
        line: format!("[Ctrl+S] Save installs the color scheme {name}. Then [p] tries the route."),
        more: Some(TRIAL_INSTALLS_NOTHING.to_owned()),
    }
}

/// What `p` and `route use` say in place of a live trial when the draft
/// uses `n` fonts that only the changes not saved activate: the console
/// draws only active fonts, so Save activates them first.
pub fn trial_save_first(n: usize) -> Message {
    let line = match n {
        1 => "The live trial needs 1 font that Save activates. [Ctrl+S] Save first.".to_owned(),
        n => format!("The live trial needs {n} fonts that Save activates. [Ctrl+S] Save first."),
    };
    Message {
        line,
        more: Some(TRIAL_INSTALLS_NOTHING.to_owned()),
    }
}

/// Why `route rm`, `route set` and `route use` refuse `head`, which no
/// route of the draft has.
pub fn no_route(head: &str) -> String {
    let group = terminal(head);
    format!("The draft has no route of {group}.")
}

/// Why `route use` writes nothing once `k` kept its live trial: the
/// route of `head`, its display group or where its parts go, changed in
/// the draft while the trial ran. `head` is empty for the roaming inputs
/// and the route to Nowhere.
pub fn changed_in_trial(head: &str) -> String {
    match head {
        "" => "This route changed in the draft while the live trial ran. vtium-config wrote nothing to the draft.".to_owned(),
        head => {
            let group = terminal(head);
            format!("The route of {group} changed in the draft while the live trial ran. vtium-config wrote nothing to the draft.")
        }
    }
}

/// Why a command refuses the display `name`, which no display connected
/// now has as its connector or its label.
pub fn no_display(name: &str) -> String {
    format!("No connected display has the name {name}. Run vtium-config flow to see the displays.")
}

/// Why a command refuses the input device `name`, which no input device
/// connected now has as its name or its label.
pub fn no_input(name: &str) -> String {
    format!(
        "No connected input device has the name {name}. Run vtium-config flow to see the input devices."
    )
}

/// Why `label` refuses `name`, which no display and no input device
/// connected now has as its name or its label.
pub fn no_part(name: &str) -> String {
    format!(
        "No connected display or input device has the name {name}. Run vtium-config flow to see the parts."
    )
}

/// Why `label` refuses `name`, which both a display and an input device
/// have.
pub fn part_twice(name: &str) -> String {
    format!(
        "A display and an input device both have the name {name}. Give the label with --display or --input."
    )
}

/// What a blank label says once it has removed the part's label.
pub const LABEL_REMOVED: &str = "This part has no label now.";

/// Why a label that starts with `#` is refused.
pub const LABEL_HASH: &str = "A label cannot start with #. vtium.conf reads # as a comment.";

/// Why a label that holds a control character, such as a new line, is
/// refused.
pub const LABEL_CONTROL: &str =
    "A label cannot hold a control character. vtium.conf holds a label on one line.";

/// What setting a label says.
pub fn label_set(label: &str) -> String {
    let label = quoted(label);
    format!("The label is now \u{201c}{label}\u{201d}.")
}
