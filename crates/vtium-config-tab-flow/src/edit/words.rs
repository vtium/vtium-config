//! What the Flow tab's editing says on screen: the display group's card
//! and what it draws, the part makers' headings, questions and choices,
//! the pickers, the labels' editor, the message line's sentences for
//! adding, clearing and revising a route, and the names of the changes
//! they make, which the message line, Undo and the File menu show. The
//! words of the page itself are in the crate's `words.rs`.
//!
//! Each message is one line at 80 columns, and each key it names is in
//! brackets.
//!
//! References:
//! - ADR-1520 D2 to D4: vtium's terms, the two allowances for labels and
//!   names, and the rules inside a sentence.
//! - ADR-1514 D1 and D2: the words beside the code that shows them, each
//!   a constant or a function whose arguments are named inside its text,
//!   with a comment that says what it is for and where it shows.
//! - ADR-1403 D7: the sentences that adding, revising and the part makers
//!   say.
//! - ADR-1403 D11, "The action bar": keys written in brackets.

use vtium_config_widgets::canvas::fit;

use crate::parts::Stage;

/// A name or a value as a message quotes it, cut so the line stays one
/// line at 80 columns.
fn quoted(text: &str) -> String {
    fit(text, 18)
}

// adding, clearing and revising a route

/// The message line for `e` where the cursor is on no route.
pub const REVISE_WHERE: &str = "Highlight a route in CONFIGURATION, then press [e] to revise it.";
/// The message line for `e` while NEW ROUTE holds parts.
pub const EDITOR_BUSY: &str =
    "NEW ROUTE holds parts. Press [a] to add them or [Esc] to clear them first.";
/// The message line once `e` has taken the roaming inputs into NEW ROUTE.
pub const ACTIVE_REVISED: &str =
    "Change the roaming inputs in NEW ROUTE. Press [a] to add them back.";
/// The message line once `e` has taken the route to Nowhere into NEW ROUTE.
pub const NONE_REVISED: &str =
    "Change the route to Nowhere in NEW ROUTE. Press [a] to add the route back.";
/// The message line once Esc has cleared a revised route, which leaves the
/// configuration without it.
pub const REVISED_DROPPED: &str = "Took the revised route out of the configuration.";
/// The message line for `a` when the roaming inputs are as they were.
pub const SAME_ACTIVE: &str = "These inputs are already set to roam.";
/// The message line for `a` when the route to Nowhere is as it was.
pub const SAME_NONE: &str =
    "These displays are already off and these inputs are already set aside.";
/// The message line once `a` has put the roaming inputs back.
pub const ACTIVE_BACK: &str = "The roaming inputs are in CONFIGURATION.";
/// The message line once `a` has put the route to Nowhere back.
pub const NONE_BACK: &str = "The route to Nowhere is in CONFIGURATION.";

/// What `e` says once the route of the display group `head` is in NEW
/// ROUTE.
pub fn path_revised(head: &str) -> String {
    let group = quoted(head);
    format!("Change {group}'s route in NEW ROUTE. Press [a] to add it back.")
}

/// What `a` says once it added the route of `head`.
pub fn path_added(head: &str) -> String {
    let group = crate::words::terminal(&quoted(head));
    format!("Added the route of {group}.")
}

/// What `a` says when the configuration holds the route already.
pub fn same_path(head: &str) -> String {
    let group = crate::words::terminal(&quoted(head));
    format!("This route is already assigned to {group}.")
}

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
    format!("A display group named {name} already exists. Choose a different name.")
}

/// Why no display group can take the name `name`.
pub fn name_invalid(name: &str) -> String {
    let name = quoted(name);
    format!("{name:?} is not a valid name. Use letters, digits, . _ + or -.")
}

/// What `p` says while the console runs a live trial of NEW ROUTE.
pub const PREVIEWING: &str =
    "Live trial on the console: press [k] there within 10 seconds to keep the route.";

/// What the message line says once `k`, pressed on the console during
/// the live trial, kept the route, `added` being what `a` says once it
/// added the route.
pub fn preview_kept(added: &str) -> String {
    format!("The live trial ended with [k]. {added}")
}

/// What the message line says when the live trial ended without `k`.
pub const PREVIEW_NOT_KEPT: &str =
    "The live trial ended without [k]. The route stays in NEW ROUTE.";

/// What the message line says when no live trial ran, as when sudo
/// refused or no vtium answered.
pub const PREVIEW_NOT_RUN: &str = "No live trial ran. The route stays in NEW ROUTE.";

/// The name of the change that adds the route of `head`, which Undo and
/// the File menu name.
pub fn adding(head: &str) -> String {
    let group = crate::words::terminal(head);
    format!("the new route of {group}")
}

/// The name of the change that takes a revised route out.
pub const REMOVING: &str = "the removal of the revised route";

// the display group's card

/// The card's line of the terminal's name.
pub const NAME: &str = "Name";
/// The card's line of the terminal's look.
pub const LOOK: &str = "Look";
/// The card's line of the VTs the terminal runs on.
pub const VTS: &str = "VTs";
/// The card's line of how many consoles the terminal has.
pub const CONSOLES: &str = "Consoles";
/// The card's line of the program each console starts.
pub const LOGIN: &str = "Login";
/// The card's line of what happens to the sessions when the display
/// group's display is unplugged.
pub const WHEN_UNPLUGGED: &str = "If its display is unplugged";
/// The card's line of whether Enter on the terminal's own keyboard
/// switches to its VT.
pub const SWITCH: &str = "Switch on Enter";
/// The card's line of a display of the route.
pub const DISPLAY: &str = "Display";
/// The card's line of an input of the route.
pub const INPUT: &str = "Input";
/// The heading of the new route's card, before its display group has a
/// route.
pub const NEW_TERMINAL: &str = "NEW ROUTE'S DISPLAY GROUP";
/// The heading of a display group's card.
pub const TERMINAL: &str = "DISPLAY GROUP";
/// The choice of If its display is unplugged that leaves the sessions
/// running.
pub const KEEP_SESSIONS: &str = "keep the sessions";
/// The choice of If its display is unplugged that ends the sessions.
pub const END_SESSIONS: &str = "end the sessions";
/// Switch on Enter's choice that is off.
pub const SWITCH_OFF: &str = "off";
/// Switch on Enter's choice that is on.
pub const SWITCH_ON: &str = "on";
/// The Login line's choice that lets a program be typed.
pub const LOGIN_OTHER: &str = "Other\u{2026}";
/// A display or an input line of the card whose device is connected.
pub const CONNECTED: &str = "connected";
/// The Look line's choice that leaves the terminal at the default look,
/// and the subflow's look box while the terminal has no look of its own.
pub const DEFAULT_LOOK: &str = "default look";
/// The foot of the new route's card: how its parts join and leave.
pub const NEW_PATH_NOTE: &str =
    "Press [Space] in PARTS to add a part or [Enter] here to remove the selected part.";
/// The message line for Enter on the VTs line of a route's card.
pub const VTS_READ_ONLY: &str = "Press [e] to revise the route and change the VTs.";
/// Beside the Name line while it is highlighted.
pub const NAME_HINT: &str = "[Enter] types a new name";
/// The message line for the Login line.
pub const LOGIN_ABOUT: &str = "Login: the program that each console of this display group starts.";
/// The message line for the Switch on Enter line.
pub const SWITCH_ABOUT: &str =
    "Switch on Enter: [Enter] on a keyboard of this route switches to its VT.";
/// Beside Switch on Enter while the policy is closed. Each of these lines
/// says "does nothing", because effect names a filter on vtium's screens.
pub const SWITCH_CLOSED: &str = "Unavailable while the policy is closed.";
/// Beside Switch on Enter while the display group is isolated.
pub const SWITCH_ISOLATED: &str =
    "Unavailable because this display group is isolated and cannot switch VTs.";
/// Beside Switch on Enter while a route's display group runs on every VT.
pub const SWITCH_EVERY_VT: &str =
    "This group uses all VTs. Press [e] and select a VT to use Switch on Enter.";
/// Beside Switch on Enter while the new route's display group runs on
/// every VT.
pub const SWITCH_EVERY_VT_NEW: &str =
    "This group uses all VTs. Select a VT above to use Switch on Enter.";
/// Beside Switch on Enter while the display group's VT is past 12.
pub const SWITCH_PAST_12: &str = "[Enter] can only switch to VTs 1 through 12.";
/// Why the card refuses an empty login command.
pub const LOGIN_EMPTY: &str = "The login command is empty. Type the full path of a program.";
/// Why the card refuses a login command that holds `#`.
pub const LOGIN_HASH: &str = "The login command holds #. vtium.conf reads # as a comment.";

/// The first choice of the Login line, which leaves the head's `login`
/// unset, naming the command vtium runs then.
pub fn login_default(command: &str) -> String {
    format!("Default: {command}")
}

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

/// The Look line of a terminal that names a look the draft does not
/// hold.
pub fn missing_look(name: &str) -> String {
    format!("{name} (not in the draft)")
}

/// What the Look line says while its look is not in the draft.
pub fn missing_look_about(name: &str) -> String {
    let name = quoted(name);
    format!("The draft has no look {name}. vtium uses the default look.")
}

/// What a card's line says once it is set. The card's heading names the
/// display group, so the line gives its name alone.
pub fn card_set(line: &str, value: &str, head: &str) -> String {
    let value = quoted(value);
    let group = quoted(head);
    format!("{line} is now {value} for {group}.")
}

/// The name of the change a card's line makes.
pub fn setting(line: &str, value: &str, head: &str) -> String {
    let group = crate::words::terminal(head);
    format!("the change of {line} to {value} for {group}")
}

// what the display group draws

/// The heading of the card's subflow: the font set, the look and the
/// effects the display group draws with.
pub const SUBFLOW_TITLE: &str = "WHAT THIS DISPLAY GROUP DRAWS";
/// The subflow's font set box while the look names no font set.
pub const FONT_SET_FROM_CONF: &str = "Font set from vtium.conf";
/// The subflow's display box while the route has no display.
pub const NO_DISPLAY_BOX: &str = "no display";
/// The subflow's effects line while the look names no vtlook.
pub const NO_VTLOOK: &str = "Effects: No filter, the built-in vtlook, which changes no color.";

/// The font set box of the subflow.
pub fn font_set_box(name: &str) -> String {
    format!("Font set {name}")
}

/// The look box of the subflow.
pub fn look_box(name: &str) -> String {
    format!("look {name}")
}

/// The effects line of the subflow, for the vtlook `name`: read, broken,
/// or not on this machine.
pub fn vtlook_line(name: &str, read: Option<bool>) -> String {
    match read {
        Some(true) => format!("Effects: the vtlook {name}. The Effects tab shows its filters."),
        Some(false) => {
            format!("Effects: vtium draws the built-in vtlook. The vtlook {name} has an error.")
        }
        None => {
            format!("Effects: vtium draws the built-in vtlook. This machine has no vtlook {name}.")
        }
    }
}

// the part makers

/// The heading over a maker's choices that match by one key.
pub const OR_CHOOSE_BY: &str = "OR CHOOSE BY";
/// The display group maker's choice that makes a display group of its
/// own.
pub const NEW_TERMINAL_CHOICE: &str = "New display group\u{2026}";
/// A picker's last line, where a value is typed.
pub const OTHER: &str = "Other\u{2026}";
/// Beside the maker's choice that matches by a udev property.
pub const ADVANCED: &str = "(advanced)";
/// A picker's line while no connected device gives a value for its key.
pub const NO_VALUES: &str =
    "No connected device gives a value. Press [Enter] on Other… to type one.";
/// Why a picker refuses an empty typed value.
pub const TYPED_EMPTY: &str = "The value is empty. Type a value, such as id:046d:c31c.";

/// A display maker's choice that matches one display by its EDID.
pub const THIS_MONITOR: &str = "This display";
/// What This display catches.
pub const THIS_MONITOR_ABOUT: &str = "one display by its EDID, on any port";
/// A display maker's choice that matches by the connector.
pub const CONNECTOR: &str = "Connector";
/// What Connector catches.
pub const CONNECTOR_ABOUT: &str = "the display on one connector, such as HDMI-A-1";
/// A display maker's choice that matches a port of a DisplayPort hub.
pub const HUB_PORT: &str = "Hub port";
/// What Hub port catches.
pub const HUB_PORT_ABOUT: &str = "the display on one port of a DisplayPort hub";
/// A display maker's choice that matches by the graphics card.
pub const GRAPHICS_CARD: &str = "Graphics card";
/// What Graphics card catches.
pub const GRAPHICS_CARD_ABOUT: &str = "every display on one graphics card";
/// An input maker's choice that matches by the USB port.
pub const USB_PORT: &str = "USB port";
/// What USB port catches.
pub const USB_PORT_ABOUT: &str = "devices plugged into one USB port";
/// An input maker's choice that matches one device by its serial number.
pub const THIS_ONE_DEVICE: &str = "This one device";
/// What This one device catches.
pub const THIS_ONE_DEVICE_ABOUT: &str = "one device by its serial number, in any port";
/// An input maker's choice that matches by make and model.
pub const MODEL: &str = "Model";
/// What Model catches.
pub const MODEL_ABOUT: &str = "every device of one make and model";
/// An input maker's choice that matches one paired Bluetooth device.
pub const BLUETOOTH_DEVICE: &str = "Bluetooth device";
/// What Bluetooth device catches.
pub const BLUETOOTH_DEVICE_ABOUT: &str = "one paired Bluetooth device";
/// An input maker's choice that matches by the name a device reports.
pub const DEVICE_NAME: &str = "Device name";
/// What Device name catches.
pub const DEVICE_NAME_ABOUT: &str = "devices that report a given name";
/// An input maker's choice that matches by the type of device.
pub const DEVICE_TYPE: &str = "Device type";
/// What Device type catches.
pub const DEVICE_TYPE_ABOUT: &str = "touchscreens, tablets, joysticks and other kinds";
/// An input maker's choice that matches by a udev property, and the
/// heading of its picker.
pub const UDEV_PROPERTY: &str = "udev property";
/// What udev property catches.
pub const UDEV_PROPERTY_ABOUT: &str = "devices with a given udev property";

/// A maker's heading and its question, for the stage `stage`.
pub fn maker_heading(stage: Stage) -> (&'static str, &'static str) {
    match stage {
        Stage::Display => ("ADD A DISPLAY", "Which displays should this route include?"),
        Stage::Input => (
            "ADD AN INPUT",
            "Which input devices should this route include?",
        ),
        Stage::Terminal => ("ADD A DISPLAY GROUP", "Where should this route go?"),
        Stage::Look => ("ADD A LOOK", "Which look should the display group use?"),
    }
}

/// What F1 opens on a picker's Other… line, which types a value for the
/// choice `label`.
pub fn typed_full(label: &str) -> String {
    format!("{OTHER}: type a value for {label}.")
}

/// A picker's line under its heading, for the match key `key`.
pub fn picker_about(key: &str) -> &'static str {
    match key {
        "path" => "each port lists what is plugged into it now",
        "edid" => "each display lists what matches it now",
        "connector" => "each connector lists what matches it now",
        "connector-path" => "each hub port lists what matches it now",
        "card" => "each graphics card lists what matches it now",
        "serial" => "each one device lists what matches it now",
        "id" => "each model lists what matches it now",
        "bluetooth" => "each bluetooth device lists what matches it now",
        "name" => "each device name lists what matches it now",
        "class" => "each device type lists what matches it now",
        _ => "each udev property lists what matches it now",
    }
}

/// What making a part says, as `Added DP-9. Press [Space] to put it in
/// NEW ROUTE.`
pub fn part_made(title: &str) -> String {
    let title = quoted(title);
    format!("Added {title}. Press [Space] to put it in NEW ROUTE.")
}

/// A typed value that holds a mark a rule's match cannot.
pub fn typed_bad_mark(typed: &str) -> String {
    let typed = quoted(typed);
    format!("The value {typed} contains # or ->. Enter only the value.")
}

/// A typed value vtium.conf cannot read, by the picker's match key: what
/// it is not, and an example of a valid one.
pub fn typed_refused(key: &str) -> &'static str {
    match key {
        "path" => "This USB port is not a port path. Example: pci-0000:00:14.0-usb-0:3.4.",
        "serial" => "This serial number is not valid. Example: 046d:c52b:0123ABCD.",
        "id" => "This model is not valid. Example: 046d:c31c.",
        "bluetooth" => "This Bluetooth address is not valid. Example: 00:1a:7d:da:71:13.",
        "name" => "This device name is not valid. Example: Logitech?USB?Receiver.",
        "class" => "This device type is not one that vtium knows. Example: touchscreen.",
        "udev" => "This udev property is not valid. Example: ID_INPUT_JOYSTICK=1.",
        "edid" => "This EDID is not valid. Example: AAA:0x0001:LARGE00001.",
        "connector" => "This connector is not valid. Example: card1/HDMI-A-1.",
        "connector-path" => "This hub port is not valid. Example: card1/DP-1-1.",
        _ => "This graphics card is not valid. Example: pci-0000:03:00.0.",
    }
}

// labels

/// Beside the label's editor: what Enter and a blank label do.
pub const LABEL_HINT: &str = "[Enter] Accept   Leave blank to remove";
/// The message line once a blank label has removed the part's label.
pub const LABEL_REMOVED: &str = "This part has no label now.";
/// Why the label's editor refuses a label that starts with `#`.
pub const LABEL_HASH: &str = "A label cannot start with #. vtium.conf reads # as a comment.";

/// What setting a label says.
pub fn label_set(label: &str) -> String {
    let label = quoted(label);
    format!("The label is now \u{201c}{label}\u{201d}.")
}

/// The name of the change that labels the part `part`.
pub fn labelling(part: &str, label: &str) -> String {
    if label.is_empty() {
        format!("the removal of the label of {part}")
    } else {
        format!("the label \u{201c}{label}\u{201d} on {part}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vtium_config_widgets::canvas::cells;

    /// Every message is one line at 80 columns: the frame draws it from
    /// the viewer's second column. Names that may be long are cut.
    #[test]
    fn each_message_fits_one_line_at_80_columns() {
        let long = "Logitech USB Receiver Keyboard Number 12";
        let mut lines: Vec<String> = [
            REVISE_WHERE,
            EDITOR_BUSY,
            ACTIVE_REVISED,
            NONE_REVISED,
            REVISED_DROPPED,
            SAME_ACTIVE,
            SAME_NONE,
            ACTIVE_BACK,
            NONE_BACK,
            VTS_READ_ONLY,
            LOGIN_ABOUT,
            SWITCH_ABOUT,
            SWITCH_EVERY_VT,
            LOGIN_EMPTY,
            LOGIN_HASH,
            NO_VALUES,
            TYPED_EMPTY,
            LABEL_REMOVED,
            LABEL_HASH,
            NO_VTLOOK,
        ]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
        lines.extend([
            path_revised(long),
            path_added(long),
            same_path(long),
            path_other_look(long),
            display_off(long),
            name_taken(long),
            name_invalid(long),
            login_not_absolute(long),
            login_missing(long),
            login_not_runnable(long),
            missing_look_about(long),
            card_set(SWITCH, long, long),
            part_made(long),
            typed_bad_mark(long),
            label_set(long),
            vtlook_line("crt-amber", Some(false)),
            vtlook_line("crt-amber", None),
        ]);
        for key in [
            "path",
            "serial",
            "id",
            "bluetooth",
            "name",
            "class",
            "udev",
            "edid",
            "connector",
            "connector-path",
            "card",
        ] {
            lines.push(typed_refused(key).to_owned());
        }
        let long: Vec<String> = lines
            .into_iter()
            .filter(|l| cells(l) > 79)
            .map(|l| format!("{} cells: {l}", cells(&l)))
            .collect();
        assert!(long.is_empty(), "{long:#?}");
    }
}
