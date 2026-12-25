//! The frame every screen of the TUI shares: the top row, the viewer and
//! the action bar. The top row holds the File and Actions menus, the six
//! tabs and the open document's facts. The viewer fills the rows between
//! a rule under the top row and a rule over the bottom row, and the open
//! tab draws in it. The bottom row is the action bar, where each action
//! is a button that names its key.
//!
//! [`FrameLayout`] works out where everything goes from the screen's size
//! and what the frame holds, without drawing. Its [`Places`] say what a
//! click at each cell hits, so update reads the same places the view
//! draws, and a click lands on what it hits. The view then draws the
//! frame from the same layout with [`FrameLayout::draw`], and the open tab
//! draws into [`Regions::viewer`].
//!
//! References:
//! - ADR-1403 D11, "The frame": the three regions, the top row's facts
//!   and how they shorten, and the message on the viewer's last row.
//! - ADR-1206 D4, "One frame for every screen": one layout function
//!   computes the frame with ratatui's Layout and returns the places that
//!   update reads.
//! - ADR-1206 D4, the color roles: every colored element is drawn through
//!   a named role.

mod bar;
mod layout;
mod places;
mod top;
pub mod words;

pub use bar::{Bar, Button, Side};
pub use layout::{Options, Regions, SEARCH_ROWS_MAX};
pub use places::{Hit, Places};
pub use top::{Count, Facts, MenuName, Mode, TabName, TopRow};

use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;

use crate::color::Style;
use crate::roles::Role;
use vtium_widgets::paint::{Run, clear, paint};

/// A message at the foot of the viewer, such as what the last action did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    /// The message. One wider than the screen wraps onto the rows above
    /// the action bar that [`message_rows`] counts.
    pub text: String,
    /// The role it is drawn in, such as [`Role::Problems`] for a refusal.
    pub role: Role,
}

/// The cells a message's words take on a screen `width` cells wide: all
/// but the blank before them.
fn message_width(width: u16) -> u16 {
    width.saturating_sub(1)
}

/// The rows `text` takes as a message on a screen `width` cells wide,
/// broken between words, so it ends with its last word at 80 columns as at
/// 100: the value of [`Options::message`] while it shows.
///
/// References:
/// - The UI spec's every-screen.md, rules 15 and 16: a message wraps, and
///   never ends in an ellipsis.
pub fn message_rows(text: &str, width: u16) -> u16 {
    let lines = crate::canvas::wrap(text, usize::from(message_width(width)), usize::MAX);
    u16::try_from(lines.len()).unwrap_or(u16::MAX)
}

/// Where everything of the frame goes on a screen, worked out once from
/// the screen's size, the top row, the action bar's buttons and what the
/// frame holds.
#[derive(Clone, Debug)]
pub struct FrameLayout {
    regions: Regions,
    top: top::TopLayout,
    bar: bar::BarLayout,
    places: Places,
}

impl FrameLayout {
    /// The frame of a screen of `area`, with `top` on its top row and the
    /// buttons of `bar` on its action bar.
    pub fn new(area: Rect, options: Options, top: &TopRow<'_>, bar: &Bar) -> FrameLayout {
        let regions = Regions::of(area, options);
        let top = top::layout(regions.top, top);
        let bar = bar::layout(regions.bar, bar);
        let places = Places {
            menus: top.menus,
            tabs: top.tabs.clone(),
            not_saved: top.not_saved,
            problems: top.problems,
            buttons: bar.shown.clone(),
            more: bar.more,
            hidden: bar.hidden.clone(),
            regions,
        };
        FrameLayout {
            regions,
            top,
            bar,
            places,
        }
    }

    /// The frame's regions: the open tab draws in [`Regions::viewer`].
    pub fn regions(&self) -> &Regions {
        &self.regions
    }

    /// What a click at each cell of the frame hits.
    pub fn places(&self) -> &Places {
        &self.places
    }

    /// Draws the top row, the two rules, the message and the action bar
    /// into `buf`, in color where `color` holds. The viewer and the search
    /// rows are left to the open tab and the search component.
    pub fn draw(&self, buf: &mut Buffer, message: Option<&Message>, color: bool) {
        clear(buf, self.regions.top);
        clear(buf, self.regions.bar);
        paint(buf, &self.top.runs, color);
        for rule in [self.regions.top_rule, self.regions.bottom_rule] {
            let line = "─".repeat(usize::from(rule.width));
            paint(buf, &[Run::new(rule.x, rule.y, line, Style::PLAIN)], color);
        }
        if let (Some(area), Some(message)) = (self.regions.message, message) {
            clear(buf, area);
            let lines = crate::canvas::wrap(
                &message.text,
                usize::from(message_width(area.width)),
                usize::from(area.height),
            );
            let runs: Vec<Run> = (area.y..)
                .zip(lines)
                .map(|(y, line)| Run::new(area.x.saturating_add(1), y, line, message.role.look()))
                .collect();
            paint(buf, &runs, color);
        }
        paint(buf, &self.bar.runs, color);
    }
}
