//! The Actions menu: what acts at once on this machine or on the console,
//! outside the document, and so never waits for Save. The open tab's own
//! items follow the menu's two, after a separator.
//!
//! Install as a system font… is greyed out with its reason anywhere but on
//! a font file of the person's own. A look reaches the console through
//! Use, on `u` in the Looks tab, which is no item here.
//!
//! References:
//! - ADR-1403 D11, "The menus": Actions' items, letters and shortcuts,
//!   each greyed out with its reason where it cannot run.
//! - ADR-1403 D11, its note of 2026-11-29 under "The menus": Try live leaves the menu.
//! - ADR-1206 D9: a tab adds its own items to the Actions menu.

use vtium_config_core::ui::Action;
use vtium_config_widgets::menu::Item;
use vtium_config_widgets::tab::MenuItem;

use super::{Choice, Line, Then, words};

/// The row of Read devices again, which the shell acts on from any tab.
pub const READ_DEVICES: &str = "d.view.flow";

/// The tab whose key `d` reads the devices, where the menu shows `d`
/// beside Read devices again.
const READ_DEVICES_TAB: &str = "view:flow";

/// The action of Install as a system font…, which the shell acts on with
/// the font file the open tab highlights.
pub const SYSTEM_FONT: &str = "actions.system-font";

/// The Actions menu's lines, with `tab_items`, the open tab's own items,
/// after them. `node` is the open tab's node: only the Flow tab reads the
/// devices on `d`, so only there does the menu show `d` beside Read
/// devices again. `own_font` says whether the open tab highlights a font file
/// from the person's own folders, which Install as a system font… copies.
pub fn lines(tab_items: Vec<MenuItem<Action>>, node: Option<&str>, own_font: bool) -> Vec<Line> {
    let mut install = Item::new(words::INSTALL_SYSTEM_FONT).letter('i');
    if !own_font {
        install = install.greyed(crate::live::words::NOT_OWN);
    }
    let mut read = Item::new(words::READ_DEVICES_AGAIN).letter('r');
    if node == Some(READ_DEVICES_TAB) {
        read = read.shortcut("d");
    }
    let mut lines = vec![
        Line::Choice(Choice {
            item: read,
            then: Then::Act(Action::of(READ_DEVICES)),
        }),
        Line::Choice(Choice {
            item: install,
            then: Then::Act(Action::of(SYSTEM_FONT)),
        }),
    ];
    if !tab_items.is_empty() {
        lines.push(Line::Separator);
    }
    lines.extend(tab_items.into_iter().map(|t| {
        Line::Choice(Choice {
            item: Item::from(&t),
            then: Then::Act(t.action),
        })
    }));
    lines
}
