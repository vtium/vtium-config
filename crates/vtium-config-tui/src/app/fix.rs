//! `[f] Fix`: the shell readies a problem's fix for the loop, which plays
//! its macro in the open session.
//!
//! A fix comes from the Problems list's line, or from the open tab where
//! its screen shows a problem: a look's card, a font set's detail or a
//! setting's row. The tab answers the fix through the `Tab` trait's
//! [`fix`](vtium_config_widgets::tab::Tab::fix), and the shell plays it,
//! so a fix from a tab's screen plays the same macro, from the same
//! table, as the Problems list's line does. The action bar offers `[f]
//! Fix` on those screens only while the tab answers a fix.
//!
//! A fix plays once the TUI rests, every question to the font helper
//! answered, and that can take a while on a first start, while the font
//! helper reads the fonts found. Until then the message row says that the
//! fix waits for the font helper.
//!
//! Every macro of the fixes table starts from a tab with nothing open over
//! it. So before the loop plays the fix, the shell closes every sheet and
//! level open over the tab, and steps out of the levels the tab keeps
//! open over its own list with Esc, as the person would: the card, the
//! detail or the section's keys. Esc on those keeps every change.
//!
//! References:
//! - ADR-1403 D11, "Problems and their fixes": `[f] Fix` on the Problems
//!   list and where a problem shows, from one table.
//! - ADR-1208 D11: a fix plays as a macro in the open session.
//! - ADR-1206 D9: the shell asks the open tab through the trait, whose
//!   default answers no fix.

use vtium_config_core::fixes::Fix;
use vtium_config_core::ui::{Effect, Message};
use vtium_config_widgets::keys::{Code, Key};

use super::update::{TREE_DEPTH, tab_of};
use super::{App, words};

impl App {
    /// The fix of the problem the open tab's screen shows, which `[f] Fix`
    /// plays there, `None` where the screen shows none.
    pub fn fix_here(&self) -> Option<Fix> {
        self.tabs.get(self.nav.tab())?.fix(&self.shared)
    }

    /// `[f] Fix` on a tab's screen: readies the fix the tab answers. A
    /// screen that shows no problem offers no `[f] Fix`, and a key that
    /// reaches the row there does nothing.
    pub(super) fn fix_shown(&mut self) -> Vec<Effect> {
        match self.fix_here() {
            Some(fix) => self.fix(fix),
            None => Vec::new(),
        }
    }

    /// Readies `fix` for the loop to play: every sheet and level open over
    /// the tab closes, and the tab steps back to its list, so the fix's
    /// macro starts from a tab with nothing open, as every macro of the
    /// fixes table does. A fix whose macro cannot be made says why on the
    /// message row and closes nothing.
    pub(super) fn fix(&mut self, fix: Fix) -> Vec<Effect> {
        if let Err(why) = fix.to_macro() {
            self.shared.say(why);
            return Vec::new();
        }
        let (tab, len) = (self.nav.tab(), self.tabs.len());
        self.nav.go_clear(tab, len);
        let effects = self.back_to_list();
        self.fix = Some(fix);
        effects
    }

    /// Says on the message row that the fix waits for the font helper
    /// while `waits`, and takes that line away once the fix no longer
    /// waits, where the row still shows it. Returns whether the message
    /// row changed, so the loop draws it before it waits.
    pub(crate) fn fix_waits(&mut self, waits: bool) -> bool {
        let line = Message {
            line: words::FIX_WAITS.to_owned(),
            more: None,
        };
        let shown = self.shared.message.as_ref() == Some(&line);
        match (waits, shown) {
            (true, false) => self.shared.message = Some(line),
            (false, true) => self.shared.message = None,
            _ => return false,
        }
        true
    }

    /// Steps out of what the open tab keeps open over its list with Esc,
    /// until the node is the tab's own or Esc moves no further.
    fn back_to_list(&mut self) -> Vec<Effect> {
        let esc = Key::plain(Code::Escape);
        let mut effects = Vec::new();
        // the tree is a few levels deep, and the bound keeps a level that
        // Esc does not leave from holding the shell
        for _ in 0..TREE_DEPTH {
            let node = self.node();
            if tab_of(node) == node {
                break;
            }
            let step = self.navigate(|nav, here, _| nav.key(&esc, here));
            effects.extend(self.follow(step));
            if self.node() == node {
                break;
            }
        }
        effects
    }
}
