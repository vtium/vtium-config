//! The policy on the Flow page: `c` opens a list box of the policies
//! under CONFIGURATION's heading, where the policy line stands, and the
//! choice kept sets the policy as one change, through the code that
//! `vtium-config set policy` runs. The policy says what vtium does with
//! an input device that no rule names.
//!
//! References:
//! - The UI spec's Flow tab rule 1 (`docs/design-notes/vtium-config/ui-spec/heads-and-rules.md`): every step that a route needs happens on the Flow tab, the policy included.
//! - The UI spec's rules on every screen, rule 9 (`docs/design-notes/vtium-config/ui-spec/every-screen.md`): the TUI and the command run the same code.
//! - ADR-1401 D3, "Policy": the values open and closed.

use std::borrow::Cow;

use ratatui_core::buffer::Buffer;
use ratatui_core::layout::{Position, Rect};
use vtium_config_core::commands::POLICY;
use vtium_config_core::document::ConfEdit;
use vtium_config_core::ui::{Action, Command, Shared};
use vtium_config_widgets::list_box::{ListBox, Outcome};
use vtium_config_widgets::tab::Choices;
use vtium_config_widgets::tab::open_list;
use vtium_settings::Policy;

use super::words;
use crate::page::Model;
use crate::page::layout::Layout;
use crate::page::layout::{POLICY_X, policy_lines};
use crate::{FlowTab, Level};

/// The node of the interface tree the list box of the policies is.
pub const NODE: &str = "flow.policy";

/// The policies, each with what vtium does under it, and the one the
/// configuration runs under now.
pub struct Policies {
    now: &'static str,
}

impl Policies {
    /// The policies, with `now` marked, as the flow reads it from the
    /// open configuration.
    pub fn of(model: &Model) -> Policies {
        let now = Policy::ALL
            .iter()
            .map(|p| p.name())
            .find(|p| *p == model.flow.policy)
            .unwrap_or_else(|| Policy::default().name());
        Policies { now }
    }
}

impl Choices<&'static str> for Policies {
    fn count(&self) -> usize {
        Policy::ALL.len()
    }

    fn text(&self, choice: usize) -> Cow<'_, str> {
        Cow::Borrowed(
            Policy::ALL
                .get(choice)
                .map_or("", |p| crate::words::policy_choice(p.name())),
        )
    }

    fn current(&self) -> Option<usize> {
        Policy::ALL.iter().position(|p| p.name() == self.now)
    }

    fn keep(&self, choice: usize) -> &'static str {
        Policy::ALL.get(choice).map_or(self.now, |p| p.name())
    }
}

/// The place of the list box under the policy line's last row, in
/// `area`, the viewer, which `c` scrolled to the document's top.
fn rect(model: &Model, list: &ListBox, c: &Policies, area: Rect) -> Rect {
    let rows = policy_lines(&model.flow, usize::from(area.width)).len();
    let line = area
        .y
        .saturating_add(u16::try_from(rows.saturating_sub(1)).unwrap_or(u16::MAX));
    let x = area
        .x
        .saturating_add(u16::try_from(POLICY_X).unwrap_or(u16::MAX))
        .saturating_sub(3);
    list.place(c, area, line, x)
}

/// Draws the list box of the policies over the page in `area`.
pub fn draw(model: &Model, list: &ListBox, buf: &mut Buffer, area: Rect, color: bool) {
    let c = Policies::of(model);
    list.draw(&c, buf, rect(model, list, &c, area), color);
}

impl FlowTab {
    /// `c` on the page: scrolls to the page's top, where the policy line
    /// is, and opens the list box of the policies under it, with the
    /// highlight on the policy now.
    pub(crate) fn open_policy(&mut self, model: &Model, layout: &Layout) -> Vec<Command> {
        let window = usize::from(self.viewer().height);
        self.state.to_top(layout, window);
        let list = open_list(NODE, &Policies::of(model));
        self.open_level(Level::Policy(list))
    }

    /// A key or a click on the list box of the policies. The choice kept
    /// sets the policy as one change, and Esc closes the box.
    pub(crate) fn policy_action(
        &mut self,
        shared: &Shared,
        model: &Model,
        mut list: ListBox,
        action: &Action,
    ) -> Vec<Command> {
        let c = Policies::of(model);
        let area = self.viewer();
        let rect = rect(model, &list, &c, area);
        let outcome = match (super::clicked(action), super::pressed(action)) {
            (Some((x, y)), _) => list.click(
                Position::new(
                    u16::try_from(x).unwrap_or(u16::MAX),
                    u16::try_from(y).unwrap_or(u16::MAX),
                ),
                &c,
                rect,
            ),
            (None, Some(key)) => list.key(&key, &c, rect),
            (None, None) => Outcome::Ignored,
        };
        match outcome {
            Outcome::Kept(policy) => {
                self.level = Level::Page;
                let edit = ConfEdit::Top {
                    key: POLICY,
                    value: Some(policy.to_owned()),
                };
                let said = words::policy_set(policy);
                super::changed(shared, words::policy_setting(policy), vec![edit], said)
                    .unwrap_or_else(|refused| refused)
            }
            Outcome::Closed => self.close_level(),
            // a click outside the list box does nothing while it is open
            Outcome::Moved | Outcome::Searched | Outcome::Ignored | Outcome::Outside => {
                self.level = Level::Policy(list);
                Vec::new()
            }
        }
    }
}
