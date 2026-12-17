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
