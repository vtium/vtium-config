//! The devices as a route sees them: what sort of input a device is, its
//! port in a reader's words, and whether a rule's match names it, as vtium
//! matches a rule.
//!
//! References:
//! - ADR-1403 D7, "Parts from the devices present": the inputs a route can
//!   take, by their class.
//! - ADR-1401 D3: a rule's match, its globs and its keys.

use crate::flow::Device;

use super::paths::{ANY_KEYBOARD, ANY_POINTER};
use super::words;

/// What sort of device a device is, by the classes it offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort {
    Keyboard,
    Pointer,
    /// Neither a keyboard nor a pointer: a power button, a receiver's
    /// System Control node, an audio jack.
    Other,
    /// A display.
    Screen,
}

/// The classes that make an input a pointer.
const POINTERS: [&str; 6] = [
    "class:mouse",
    "class:touchpad",
    "class:touchscreen",
    "class:trackball",
    "class:pointingstick",
    "class:tablet",
];

/// The sort of the input `dev`.
pub fn sort(dev: &Device) -> Sort {
    if dev.keys.iter().any(|k| k == "class:keyboard") {
        Sort::Keyboard
    } else if dev.keys.iter().any(|k| POINTERS.contains(&k.as_str())) {
        Sort::Pointer
    } else {
        Sort::Other
    }
}

/// An input's port in a reader's words: `usb-0:3.3:1.0` reads `USB 3.3`,
/// the keyboard controller of a laptop reads `built in`, and a port of
/// another kind is given as it is.
pub fn port_words(detail: &str) -> String {
    if let Some(at) = detail.rfind("usb-") {
        let rest = detail.get(at.saturating_add(4)..).unwrap_or_default();
        // the bus number before the first `:`, and the interface after the
        // second, say nothing a reader looks for
        let mut parts = rest.split(':');
        let first = parts.next().unwrap_or_default();
        let port = parts.next().unwrap_or(first);
        return words::usb_port(port);
    }
    if detail.contains("i8042") {
        return words::BUILT_IN.to_owned();
    }
    detail.to_owned()
}

/// Whether the device `dev` holds every token of the match `sel`, as far
/// as vtium-config can tell from the keys it lists: a path takes the paths
/// below it, a name and a connector are globs, and a udev property, which
/// the list of keys does not carry, is taken to hold.
pub fn matches(dev: &Device, sel: &str) -> bool {
    sel.split_whitespace().all(|t| {
        if t == "*" {
            return true;
        }
        if t == ANY_POINTER {
            return sort(dev) == Sort::Pointer;
        }
        if t == ANY_KEYBOARD {
            return dev
                .keys
                .iter()
                .any(|k| k == "class:keyboard" || k == "class:key");
        }
        if let Some(pattern) = t.strip_prefix("name:") {
            return glob(pattern, &dev.name);
        }
        if t.starts_with("udev:") {
            return true;
        }
        dev.keys
            .iter()
            .any(|k| (t.starts_with("path:") && k.starts_with(t)) || glob(t, k))
    })
}

/// Whether `text` matches the glob `pattern`, as vtium matches a rule's
/// name or connector. A pattern with no `*` or `?` matches only itself, so
/// the comparison that most parts need skips the glob's work.
fn glob(pattern: &str, text: &str) -> bool {
    if pattern.contains(['*', '?']) {
        vtium_settings::glob(pattern, text)
    } else {
        pattern == text
    }
}
