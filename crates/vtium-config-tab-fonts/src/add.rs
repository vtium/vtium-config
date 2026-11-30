//! Add to a font set, on `a`: the question that puts an active font into
//! a font set. It works where Space works, on a family or a single style,
//! and never on bitmap or outline, a class or Active fonts itself, which
//! are too wide to put into one role.
//!
//! The question is two list boxes under the highlighted row. The first
//! lists the font sets, New font set first; a font set that ships with
//! vtium says that it is copied first. The second lists the roles the font
//! fits, the text font always among them. Keeping a role hands the Looks
//! tab the font, the font set and the role, and the Looks tab opens that
//! font set's form at the role with the font chosen. Esc closes the
//! question and changes nothing. The facts beside the list name the font
//! and what the question asks, and for a proportional font that would
//! fill the text font, they say that its text looks uneven.
//!
//! References:
//! - ADR-1403 D11, its note of 2026-11-29: Add to a font set, its question, and the form it opens.
//! - ADR-1205 D2: a family or a single style, never a whole class.
//! - ADR-1205 D6, its note of 2026-11-29: the roles a font fits, and a proportional face in the text role.

use std::borrow::Cow;
use std::path::PathBuf;

use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;
use vtium_config_core::fontset::{self, SetRole, ToFontSet};
use vtium_config_core::fontuse::State;
use vtium_config_core::ui::{Action, Carries, Change, Command, Message, Request, Shared};
use vtium_config_widgets::list_box::{ListBox, Outcome};
use vtium_config_widgets::roles::Role;
use vtium_config_widgets::tab::Choices;
use vtium_font_helper::describe::Face;

use crate::facts::FactLine;
use crate::layout::Panes;
use crate::list::Sel;
use crate::states::{Item, Known};
use crate::tree::{Entry, Level};
use crate::{Fonts, words};

/// The row of `a`, which the action handed the Looks tab carries too.
pub const ROW: &str = "a.view.fonts";
/// The node of the question's list boxes.
pub const NODE: &str = "fonts.add-to-set";
/// The tab the question hands the font to.
const LOOKS: &str = "looks";

/// The font the question puts into a font set: its name, and each of its
/// active files with the faces the font helper described.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Font {
    pub name: String,
    pub files: Vec<(PathBuf, Vec<Face>)>,
}

impl Font {
    /// The file to hand over for `role`: for the text font, a file whose
    /// face is the upright regular one where there is one, else any face
    /// that fits; for another role, the first file whose face fits it;
    /// else the first file.
    fn file_for(&self, role: SetRole) -> Option<&PathBuf> {
        let fits = |faces: &[Face]| faces.iter().any(|f| fontset::fits(f, role));
        let regular = |faces: &[Face]| {
            faces
                .iter()
                .any(|f| f.style.is_empty() || f.style.eq_ignore_ascii_case("regular"))
        };
        let pick = |want: &dyn Fn(&[Face]) -> bool| {
            self.files
                .iter()
                .find(|(_, faces)| want(faces))
                .map(|(p, _)| p)
        };
        (role == SetRole::Text)
            .then(|| pick(&|f: &[Face]| fits(f) && regular(f)))
            .flatten()
            .or_else(|| pick(&fits))
            .or_else(|| self.files.first().map(|(p, _)| p))
    }

    /// The roles the font fits, in the order vtium tries them, the text
    /// font always among them.
    fn roles(&self) -> Vec<SetRole> {
        SetRole::ALL
            .into_iter()
            .filter(|r| {
                *r == SetRole::Text
                    || self
                        .files
                        .iter()
                        .any(|(_, faces)| faces.iter().any(|f| fontset::fits(f, *r)))
            })
            .collect()
    }

    /// Whether the face the text font would take is proportional.
    fn proportional_text(&self) -> bool {
        self.file_for(SetRole::Text)
            .and_then(|p| self.files.iter().find(|(q, _)| q == p))
            .and_then(|(_, faces)| faces.first())
            .is_some_and(fontset::proportional)
    }
}

/// What the question asks now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    /// Which font set.
    Set,
    /// Which role, in the font set chosen, `None` for a new one.
    Role { set: Option<String> },
}

/// A font set the first list box offers, and whether it ships with vtium,
/// so its form makes a copy of the person's own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offered {
    pub name: String,
    pub ships: bool,
}

/// The question, open over the list: the font, what it asks, the font
/// sets it offers, and the list box of its choices. Whether each font set
/// ships with vtium takes a look at the font sets' category folders, so
/// the question looks once, when it opens, and every frame and key reads
/// what it found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Adding {
    pub font: Font,
    pub step: Step,
    pub sets: Vec<Offered>,
    pub list: Box<ListBox>,
}

/// One choice of the question's list boxes.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Pick {
    Set(Option<String>),
    Role(SetRole),
}

/// The question's choices on `shared`: the font sets, or the roles.
struct Asked {
    texts: Vec<String>,
    picks: Vec<Pick>,
}

impl Asked {
    fn of(adding: &Adding) -> Asked {
        Asked::on(&adding.font, &adding.step, &adding.sets)
    }

    fn on(font: &Font, step: &Step, sets: &[Offered]) -> Asked {
        let (texts, picks) = match step {
            Step::Set => {
                let mut texts = vec![words::NEW_FONT_SET.to_owned()];
                let mut picks = vec![Pick::Set(None)];
                for set in sets {
                    texts.push(if set.ships {
                        words::set_copied_first(&set.name)
                    } else {
                        set.name.clone()
                    });
                    picks.push(Pick::Set(Some(set.name.clone())));
                }
                (texts, picks)
            }
            Step::Role { .. } => font
                .roles()
                .into_iter()
                .map(|r| (words::role_name(r).to_owned(), Pick::Role(r)))
                .unzip(),
        };
        Asked { texts, picks }
    }
}

impl Choices<Pick> for Asked {
    fn count(&self) -> usize {
        self.picks.len()
    }

    fn text(&self, choice: usize) -> Cow<'_, str> {
        self.texts
            .get(choice)
            .map_or(Cow::Borrowed(""), |t| Cow::Borrowed(t.as_str()))
    }

    fn current(&self) -> Option<usize> {
        None
    }

    fn keep(&self, choice: usize) -> Pick {
        self.picks.get(choice).cloned().unwrap_or(Pick::Set(None))
    }
}

/// The font sets a font can go into, by name: the installed ones and
/// those the document adds, less those it removes at the next save; each
/// with whether it ships with vtium.
fn font_sets(shared: &Shared) -> Vec<Offered> {
    let document = shared.document();
    let sets = &document.content().font_sets;
    let mut names: std::collections::BTreeSet<String> =
        document.installed().frits.keys().cloned().collect();
    names.extend(sets.kept.keys().cloned());
    names.retain(|n| !sets.removed.contains(n));
    names
        .into_iter()
        .map(|name| Offered {
            ships: fontset::ships(shared, &name),
            name,
        })
        .collect()
}

/// A message with nothing behind it.
fn say(line: impl Into<String>) -> Vec<Command> {
    vec![Command::Change(Change::Say(Message {
        line: line.into(),
        more: None,
    }))]
}

/// What a style's file gives Add to a font set.
enum Usable {
    /// The file a font set draws, with the faces the font helper described.
    File(PathBuf, Vec<Face>),
    /// The style is not active.
    NotActive,
    /// A font of your own whose system copy only the changes not saved
    /// make, so no font set can name the copy before the save.
    AfterSave,
}

/// The font the highlighted row stands for, or what the message line says
/// instead: a family's active files, or a style's file where it is
/// active. A font of your own that is a system font too is active through
/// its system copy, which is the file vtium draws, so the copy goes over,
/// as Space activates it, and the Looks tab's form offers it as it offers
/// every active system font.
fn font_at(tab: &Fonts, shared: &Shared, known: &Known) -> Result<Font, String> {
    let fonts = &shared.found.fonts;
    let table = shared.fonts.table();
    let one = |at: usize| -> Usable {
        let Some(f) = known.items.get(at).and_then(|item| match item {
            Item::File(i) => fonts.files().get(*i),
            _ => None,
        }) else {
            return Usable::NotActive;
        };
        if known.state(at) != Some(&State::Active) {
            return Usable::NotActive;
        }
        match fonts.file(table.acting(f.path())) {
            Some(drawn) => Usable::File(drawn.path().to_path_buf(), drawn.faces().to_vec()),
            None => Usable::AfterSave,
        }
    };
    // a style by its family and style, as its facts head it
    let name_of = |at: usize| {
        let family = known
            .fields
            .get(at)
            .map(|f| f[0].clone())
            .unwrap_or_default();
        match known.items.get(at) {
            Some(Item::File(i)) => fonts
                .files()
                .get(*i)
                .and_then(|f| f.faces().first())
                .map_or(family, |face| words::face_name(&face.family, &face.style)),
            _ => family,
        }
    };
    let e = match tab.sel {
        Sel::Node(id) => known.node_entry(id),
        Sel::Item(item) => known.item_entry(item),
        Sel::Active(item) => known.active_entry(item),
        Sel::Filter | Sel::Activate => None,
    }
    .ok_or_else(|| words::ADD_ON_GROUP.to_owned())?;
    match known.entry(e) {
        Some(Entry::Node(n)) if n.level == Level::Family => {
            let name = vtium_config_widgets::canvas::printable(&n.name);
            let mut after_save = false;
            let mut files = Vec::new();
            for at in known.tree.under(&known.layout, e) {
                match one(at) {
                    Usable::File(path, faces) => files.push((path, faces)),
                    Usable::AfterSave => after_save = true,
                    Usable::NotActive => {}
                }
            }
            match (files.is_empty(), after_save) {
                (false, _) => Ok(Font { name, files }),
                (true, true) => Err(words::add_after_save(&name)),
                (true, false) => Err(words::add_not_active(&name)),
            }
        }
        Some(Entry::Node(_)) | None => Err(words::ADD_ON_GROUP.to_owned()),
        Some(Entry::Leaf { at, .. }) => match known.items.get(*at) {
            Some(Item::BuiltIn(_)) => Err(words::ADD_BUILT_IN.to_owned()),
            _ => {
                let name = vtium_config_widgets::canvas::printable(&name_of(*at));
                match one(*at) {
                    Usable::File(path, faces) => Ok(Font {
                        name,
                        files: vec![(path, faces)],
                    }),
                    Usable::AfterSave => Err(words::add_after_save(&name)),
                    Usable::NotActive => Err(words::add_not_active(&name)),
                }
            }
        },
    }
}

/// Whether `a` on the highlighted row adds a font to a set, rather than
/// saying why it does not, so the bar offers it only there.
pub fn adds(tab: &Fonts, shared: &Shared, known: &Known) -> bool {
    font_at(tab, shared, known).is_ok()
}

/// `a` on the highlighted row: the question opens on the font sets, or
/// the message line says why it does not.
pub fn start(tab: &mut Fonts, shared: &Shared) -> Vec<Command> {
    let known = tab.known(shared);
    match font_at(tab, shared, &known) {
        Ok(font) => {
            let sets = font_sets(shared);
            let list = Box::new(ListBox::open(NODE, &Asked::on(&font, &Step::Set, &sets)));
            tab.open = crate::Open::Adding(Box::new(Adding {
                font,
                step: Step::Set,
                sets,
                list,
            }));
            Vec::new()
        }
        Err(why) => say(why),
    }
}

/// Where the question's list box goes: under the highlighted row of the
/// list, or under the filter line where the row is not in sight.
pub fn rect(tab: &Fonts, shared: &Shared, adding: &Adding) -> Rect {
    let panes = Panes::of(tab.seen.get());
    let area = Rect::new(
        panes.list.x,
        panes.list.y,
        panes.list.width,
        tab.seen.get().height,
    );
    let known = tab.known(shared);
    let y = tab
        .pane(&known, shared)
        .places(panes.list)
        .iter()
        .find(|(_, s)| *s == tab.sel)
        .map_or(panes.list.y, |(r, _)| r.y);
    adding
        .list
        .place(&Asked::of(adding), area, y, panes.list.x.saturating_add(1))
}

/// The keys and clicks of the question: a kept font set moves on to the
/// roles, a kept role hands the Looks tab the font, and Esc closes the
/// question unchanged.
pub fn update(tab: &mut Fonts, shared: &Shared, action: &Action) -> Vec<Command> {
    let crate::Open::Adding(adding) = &tab.open else {
        return Vec::new();
    };
    let rect = rect(tab, shared, adding);
    let asked = Asked::of(adding);
    let at = crate::act::click(action);
    let key = crate::act::pressed(action);
    let crate::Open::Adding(adding) = &mut tab.open else {
        return Vec::new();
    };
    let outcome = match (at, key) {
        (Some(at), _) => adding.list.click(at, &asked, rect),
        (None, Some(key)) => adding.list.key(&key, &asked, rect),
        (None, None) => Outcome::Ignored,
    };
    match outcome {
        Outcome::Kept(Pick::Set(set)) => {
            let step = Step::Role { set };
            *adding.list = ListBox::open(NODE, &Asked::on(&adding.font, &step, &adding.sets));
            adding.step = step;
            Vec::new()
        }
        Outcome::Kept(Pick::Role(role)) => {
            let set = match &adding.step {
                Step::Role { set } => set.clone(),
                Step::Set => None,
            };
            let path = adding.font.file_for(role).cloned();
            tab.open = crate::Open::Nothing;
            let Some(path) = path else {
                return Vec::new();
            };
            vec![Command::Request(Request::Hand {
                tab: LOOKS,
                action: Action {
                    row: ROW,
                    carries: Carries::FontSet(Box::new(ToFontSet { set, role, path })),
                },
            })]
        }
        Outcome::Closed | Outcome::Outside => {
            tab.open = crate::Open::Nothing;
            Vec::new()
        }
        Outcome::Moved | Outcome::Searched | Outcome::Ignored => Vec::new(),
    }
}

/// The facts beside the list while the question is open, `width` cells
/// wide: the font, what the question asks, and what the highlighted
/// choice means, each wrapped to the pane.
pub fn lines(adding: &Adding, width: usize) -> Vec<FactLine> {
    let asked = Asked::of(adding);
    let highlighted = asked.picks.get(adding.list.highlight());
    let mut parts: Vec<(String, Role)> = vec![(words::add_title(&adding.font.name), Role::Heading)];
    match &adding.step {
        Step::Set => {
            parts.push((words::ASK_SET.to_owned(), Role::Row));
            if let Some(Pick::Set(Some(name))) = highlighted
                && adding.sets.iter().any(|s| s.ships && s.name == *name)
            {
                parts.push((words::SHIPS_COPIED.to_owned(), Role::Dim));
            }
        }
        Step::Role { set } => {
            let into = set.as_deref().unwrap_or(words::NEW_FONT_SET);
            parts.push((words::ask_role(into), Role::Row));
            if highlighted == Some(&Pick::Role(SetRole::Text)) && adding.font.proportional_text() {
                parts.push((
                    vtium_config_core::words::PROPORTIONAL.to_owned(),
                    Role::Warning,
                ));
            }
        }
    }
    let mut out: Vec<FactLine> = Vec::new();
    for (text, role) in parts {
        if !out.is_empty() {
            out.push(Vec::new());
        }
        for part in vtium_config_widgets::canvas::wrap(&text, width.max(8), usize::MAX) {
            out.push(vec![(part, role)]);
        }
    }
    out
}

/// Whether the question's list box offers its search: where its choices
/// are more than it shows at once.
pub fn offers_search(tab: &Fonts, shared: &Shared, adding: &Adding) -> bool {
    adding
        .list
        .offers_search(&Asked::of(adding), rect(tab, shared, adding))
}

/// Draws the question's list box over the list.
pub fn draw(tab: &Fonts, adding: &Adding, shared: &Shared, buf: &mut Buffer, color: bool) {
    adding
        .list
        .draw(&Asked::of(adding), buf, rect(tab, shared, adding), color);
}

/// The search of the question's list box, where it has one.
pub fn search(adding: &Adding) -> Option<&vtium_config_widgets::search::Search> {
    adding.list.filter()
}

/// The parts of the question's list box, for clicks.
pub fn places(
    tab: &Fonts,
    shared: &Shared,
    adding: &Adding,
) -> vtium_config_widgets::list_box::Places {
    adding
        .list
        .places(&Asked::of(adding), rect(tab, shared, adding))
}
