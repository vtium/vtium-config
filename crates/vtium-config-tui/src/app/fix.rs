//! Fix resolves the problem in the draft or opens the relevant editor.
//! Both the Problems list and a tab showing a problem call this code.
//!
//! References:
//! - ADR-1403 D11, "Problems and their fixes": Fix on the list and at the problem.
//! - ADR-1208 D11: Fix calls the operation directly.

use vtium_config_core::fixes::{Fix, Kind, words};
use vtium_config_core::fontuse::activate::{Activated, Scope};
use vtium_config_core::ui::{Action, Effect};

use super::App;

impl App {
    /// The problem shown on the open tab, where it offers Fix.
    pub fn fix_here(&self) -> Option<Fix> {
        self.tabs.get(self.nav.tab())?.fix(&self.shared)
    }

    /// The same action as Fix on the corresponding Problems line.
    pub(super) fn fix_shown(&mut self) -> Vec<Effect> {
        self.fix_here().map_or_else(Vec::new, |fix| self.fix(fix))
    }

    /// Activate only the fonts in scope. For a problem that needs a
    /// choice, show the item and say what the person can do there.
    pub(super) fn fix(&mut self, fix: Fix) -> Vec<Effect> {
        let (target, advice) = match fix.kind {
            Kind::FontsNotActive | Kind::LookFontsNotActive => {
                let scope = if fix.kind == Kind::LookFontsNotActive {
                    Scope::Look(fix.item.as_deref())
                } else {
                    Scope::All
                };
                let done = Activated::within(self.shared.fonts.used(), scope);
                self.nav.go_clear(self.nav.tab(), self.tabs.len());
                return self.apply(done.commands());
            }
            Kind::FontFailsTrust => ("fonts", words::FAILS_TRUST),
            Kind::FontOwnFolder => ("fonts", words::OWN_FOLDER),
            Kind::FontMissing => ("looks", words::FONT_MISSING),
            Kind::LookFontSetMissing => ("looks", words::FONT_SET_MISSING),
            Kind::FontSetFile => ("looks", words::FONT_SET_FILE),
            Kind::HeadLookMissing => ("flow", words::LOOK_MISSING),
            Kind::NoRoute => ("flow", words::NO_ROUTE),
            Kind::BadSetting => ("settings", words::BAD_SETTING),
            Kind::ConfLine => {
                self.nav.go_clear(self.nav.tab(), self.tabs.len());
                self.show_changes(&Action::of(crate::changes::OPEN));
                self.shared.say(words::CONF_LINE.to_owned());
                return Vec::new();
            }
            // The Problems list opens the full report for an external file.
            Kind::OtherFile => return Vec::new(),
        };
        let Some(index) = self.tab_at(target) else {
            return Vec::new();
        };
        self.nav.go_clear(index, self.tabs.len());
        self.shared.say(advice.to_owned());
        let commands = self
            .tabs
            .get_mut(index)
            .map_or_else(Vec::new, |tab| tab.show_problem(&self.shared, &fix));
        self.apply(commands)
    }
}
