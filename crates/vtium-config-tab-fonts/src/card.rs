//! A font's card, which Enter opens on a family among the fonts for text:
//! the family's name, its styles, its state in one sentence, the looks
//! that use it, and a sample of the family under them, where the list's
//! picture stands. `[u] Use in a look` gives the font to a look, the
//! console's look unless the person picks another, through the same pick
//! as the font picker and `vtium-config look set --font`. A font in the
//! person's home folder asks one question first, and its yes installs the
//! font for everyone as part of the same change. `[f] Files` shows the
//! family's files in the tree by file type, where each file has its path,
//! size and trust check, and Space acts on a single style.
//!
//! References:
//! - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md, "The screens", a font's card: a sample, the styles the family has, its state in one sentence, the looks that use it, and `[u] Use in a look`; each file, Activate and Deactivate for a single style, and Install for everyone behind More.
//! - docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md, "When the font is not ready": a pick of a font in the home folder asks one question.
//! - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 9: the card's pick runs the same code as `look set --font`.

use std::borrow::Cow;

use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;
use vtium_config_core::fontpick::{self, FontState, own};
use vtium_config_core::ui::{Action, Carries, Change, Command, Message, Request, Shared};
use vtium_config_widgets::canvas;
use vtium_config_widgets::list_box::{ListBox, Outcome as BoxOutcome};
use vtium_config_widgets::roles::Role;
use vtium_config_widgets::tab::Choices;

use crate::list::put_spans;
use crate::states::Known;
use crate::text::TextRow;
use crate::tree::NodeId;
use crate::words;

/// The node of a font's card.
pub const NODE: &str = "fonts.card";
/// The node of the list box of the looks under a font's card.
pub const NODE_LOOKS: &str = "fonts.card.looks";
/// The row of `u`, Use in a look, which the question of a font in the
/// home folder hands back with the look it asked about.
pub const ROW_USE: &str = "u.layer.font-card";
/// The row of `f`, the family's files.
pub const ROW_FILES: &str = "f.layer.font-card";

/// A font's card, open over the list: the family node it shows, and the
/// list box of the looks while `u` has it open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    pub id: NodeId,
    pub looks: Option<Box<ListBox>>,
}

/// The looks a pick can give the font, as the list box's choices: the
/// console's look first, marked.
pub struct LookChoices {
    looks: Vec<String>,
    console: bool,
}

impl LookChoices {
    pub fn of(shared: &Shared) -> LookChoices {
        let looks = fontpick::shared::looks(shared);
        let console =
            fontpick::shared::console_look(shared).is_some_and(|c| looks.first() == Some(&c));
        LookChoices { looks, console }
    }

    /// The look of the choice `choice`.
    pub fn look(&self, choice: usize) -> Option<&str> {
        self.looks.get(choice).map(String::as_str)
    }
}

impl Choices<usize> for LookChoices {
    fn count(&self) -> usize {
        self.looks.len()
    }

    fn text(&self, choice: usize) -> Cow<'_, str> {
        let name = self.looks.get(choice).map_or("", String::as_str);
        if choice == 0 && self.console {
            Cow::Owned(words::this_console(name))
        } else {
            Cow::Borrowed(name)
        }
    }

    fn current(&self) -> Option<usize> {
        (!self.looks.is_empty()).then_some(0)
    }

    fn keep(&self, choice: usize) -> usize {
        choice
    }
}

/// The lines of the card of the family `row`, in a card `width` cells
/// wide: its name, then its styles, its state and the looks that use it,
/// each under its label, a value wrapped under itself.
pub fn lines(
    known: &Known,
    shared: &Shared,
    row: &TextRow,
    width: usize,
) -> Vec<Vec<(String, Role)>> {
    let mut out: Vec<Vec<(String, Role)>> = vec![
        vec![(format!(" {}", row.family.name), Role::Heading)],
        Vec::new(),
    ];
    let styles = known
        .node(row.entry)
        .map(|n| n.styles.join(", "))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| words::files(row.items.len()));
    let mut users: Vec<String> = Vec::new();
    for &at in &row.items {
        if let Some(&item) = known.items.get(at) {
            for u in known.users(shared, item) {
                if let Some(look) = &u.look
                    && !users.contains(look)
                {
                    users.push(look.clone());
                }
            }
        }
    }
    let used = if users.is_empty() {
        words::NO_LOOK_USES.to_owned()
    } else {
        users.join(", ")
    };
    let value = width.saturating_sub(words::CARD_LABEL + 2).max(8);
    for (label, text, role) in [
        (words::CARD_STYLES, styles, Role::Row),
        (
            words::CARD_STATE,
            words::state_sentence(row.state).to_owned(),
            state_role(row.state),
        ),
        (words::CARD_USED_BY, used, Role::Row),
    ] {
        for (i, part) in canvas::wrap(&text, value, usize::MAX)
            .into_iter()
            .enumerate()
        {
            let label = if i == 0 { label } else { "" };
            out.push(vec![
                (
                    format!(" {label:<width$}", width = words::CARD_LABEL),
                    Role::Dim,
                ),
                (part, role),
            ]);
        }
    }
    out
}

/// The role a family's state shows in: ready as active, in your home
/// folder, not trusted and not installed as a warning, the rest dim.
pub fn state_role(state: FontState) -> Role {
    match state {
        FontState::Ready => Role::Active,
        FontState::InHome | FontState::NotTrusted | FontState::NotInstalled => Role::Warning,
        FontState::NotActive | FontState::TurnedOff => Role::Dim,
    }
}

/// Where the card's lines go in the viewer `area`: the full width, over
/// the rows the list takes, so the sample shows under them.
pub fn rect(area: Rect) -> Rect {
    let list = crate::layout::Panes::of(area).list;
    Rect::new(area.x, area.y, area.width, list.height)
}

/// Draws `lines` in `rect`, and clears the rest of it.
pub fn draw(lines: &[Vec<(String, Role)>], buf: &mut Buffer, rect: Rect, color: bool) {
    let blank = Role::Row.style(color).cell();
    for y in rect.y..rect.bottom() {
        for x in rect.x..rect.right() {
            if let Some(cell) = buf.cell_mut((x, y)) {
                cell.set_symbol(" ").set_style(blank);
            }
        }
    }
    for (i, spans) in lines.iter().enumerate() {
        let Ok(dy) = u16::try_from(i) else { break };
        if dy >= rect.height {
            break;
        }
        put_spans(
            buf,
            (rect.x, rect.y.saturating_add(dy)),
            spans,
            None,
            color,
            rect.right(),
        );
    }
}

/// Where the list box of the looks goes: under the card's lines, at the
/// label column.
pub fn looks_rect(lb: &ListBox, choices: &LookChoices, area: Rect, below: u16) -> Rect {
    let card = rect(area);
    let y = card.y.saturating_add(below);
    let x = card.x.saturating_add(
        u16::try_from(words::CARD_LABEL)
            .unwrap_or(0)
            .saturating_add(1),
    );
    lb.place(
        choices,
        Rect::new(x, card.y, card.width.saturating_sub(x), area.height),
        y,
        x,
    )
}

/// `u`: opens the list box of the looks, with the console's look first
/// and highlighted; or says why no look can take the font.
pub fn start(card: &mut Card, shared: &Shared) -> Vec<Command> {
    let choices = LookChoices::of(shared);
    if choices.count() == 0 {
        return say(words::NO_LOOK_TO_USE);
    }
    card.looks = Some(Box::new(ListBox::open(NODE_LOOKS, &choices)));
    Vec::new()
}

/// The pick of the look `choice` of [`LookChoices`] for the family `row`:
/// the one question first where the font is in the person's home folder,
/// whose yes hands back `u` with the choice and `installing`; else the
/// pick, as one change, with what the message row says of it.
pub fn pick(shared: &Shared, row: &TextRow, choice: usize, installing: bool) -> Vec<Command> {
    let choices = LookChoices::of(shared);
    let Some(look) = choices.look(choice) else {
        return Vec::new();
    };
    let family = &row.family;
    let folder = fontpick::shared::system_fonts(shared);
    let made = fontpick::shared::with_picker(shared, |picker| {
        if own::in_home(picker, family).is_empty() {
            return Picked::Made(picker.pick(look, family, None));
        }
        // the install needs the folder it copies into
        let Some(folder) = folder.as_deref() else {
            return Picked::NotRead;
        };
        if installing {
            Picked::Made(own::pick_for_everyone(picker, look, family, None, folder))
        } else {
            Picked::Ask(own::question(picker, family, folder))
        }
    });
    match made.unwrap_or(Picked::NotRead) {
        Picked::NotRead => say(words::FONTS_NOT_READ),
        Picked::Ask(question) => vec![Command::Request(Request::Ask {
            question,
            then: Action::item(ROW_USE, choice),
        })],
        Picked::Made(Err(why)) => say(why),
        // the message goes first, so a change the document refuses
        // replaces it with the reason
        Picked::Made(Ok(made)) => vec![
            Command::Change(Change::Say(Message {
                line: made.said,
                more: None,
            })),
            Command::Change(Change::Document(made.change)),
        ],
    }
}

/// What [`pick`] comes to: the pick made or refused, the one question of
/// a font in the home folder, or nothing yet, before the loop has read
/// the machine.
enum Picked {
    Made(Result<vtium_config_core::document::Made, String>),
    Ask(String),
    NotRead,
}

/// The list box of the looks' outcome: the look picked, or the box
/// closed with nothing changed.
pub fn in_looks(
    card: &mut Card,
    shared: &Shared,
    row: Option<&TextRow>,
    outcome: BoxOutcome<usize>,
) -> Vec<Command> {
    match outcome {
        BoxOutcome::Kept(choice) => {
            card.looks = None;
            row.map_or_else(Vec::new, |row| pick(shared, row, choice, false))
        }
        BoxOutcome::Closed | BoxOutcome::Outside => {
            card.looks = None;
            Vec::new()
        }
        BoxOutcome::Moved | BoxOutcome::Searched | BoxOutcome::Ignored => Vec::new(),
    }
}

/// The yes to the question of a font in the home folder: `u` handed back
/// with the look's choice.
pub fn answered(action: &Action) -> Option<usize> {
    match (action.row, &action.carries) {
        (ROW_USE, Carries::Item(choice)) => Some(*choice),
        _ => None,
    }
}

/// The message line, saying `line`.
fn say(line: impl Into<String>) -> Vec<Command> {
    vec![Command::Change(Change::Say(Message {
        line: line.into(),
        more: None,
    }))]
}
