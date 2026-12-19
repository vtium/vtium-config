//! The font sets, the color schemes and the pointer themes: the facts
//! beside the list where one is highlighted, the detail Enter opens, and
//! Space, which activates a color scheme file or a pointer theme.
//!
//! A detail is read-only: a title, then one labelled line for each fact
//! the old screen spelled out in a paragraph. A font set's detail gives
//! whether the console reads it, its fonts by role with each one's mark,
//! and what it still misses. A color scheme's gives its file or that it is
//! built in, its state, the looks that use it, and its 16 colors with its
//! foreground and background. A pointer theme's gives its folder, its
//! state and trust mark, and the looks that use it.
//!
//! References:
//! - ADR-1205 D6 and D10: the pointer themes and the color schemes in the Looks tab, each activated by Space.
//! - ADR-1205 D4: a resource is active only while the batch holds it and it passes the trust rule; one that fails counts as missing.
//! - ADR-1403 D11, "One set of marks for a font": the marks' words and roles.

use std::path::{Path, PathBuf};

use vtium_config_core::batch::{self, Change as Batch};
use vtium_config_core::document::{Change, Edit};
use vtium_config_core::fontset::{self, SetRole};
use vtium_config_core::fontuse::{self, Used};
use vtium_config_core::found::{Activation, Origin, Resource};
use vtium_config_core::ui::{Change as UiChange, Command, Message, Shared};
use vtium_config_widgets::roles::Role;
use vtium_term::{Palette, Rgb};

use crate::card;
use crate::list::{self, Item, Scheme};
use crate::missing;
use crate::{schemes, sizes, words};

/// One row of a detail.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Row {
    /// A line of text in its parts, each in its role.
    Text(Vec<(String, Role)>),
    /// Four of a color scheme's colors, each with its number.
    Swatches(Vec<(u8, Rgb)>),
    /// A line of the shared interface sample in the scheme's colors.
    Sample(Vec<(String, ratatui_core::style::Style)>),
}

impl Row {
    /// A row of plain text.
    pub fn plain(text: impl Into<String>) -> Row {
        Row::Text(vec![(text.into(), Role::Row)])
    }

    /// A row of text in `role`.
    pub fn in_role(text: impl Into<String>, role: Role) -> Row {
        Row::Text(vec![(text.into(), role)])
    }

    /// A blank row.
    pub fn blank() -> Row {
        Row::Text(Vec::new())
    }

    /// A labelled fact: the label, then `parts`.
    pub fn fact(label: &str, parts: Vec<(String, Role)>) -> Row {
        let mut out = vec![(format!("{label:<10}"), Role::Dim)];
        out.extend(parts);
        Row::Text(out)
    }

    /// The row's words, as F1's text and a line without color show them.
    pub fn words(&self) -> String {
        match self {
            Row::Text(parts) => parts.iter().map(|(t, _)| t.as_str()).collect(),
            Row::Swatches(s) => s
                .iter()
                .map(|(n, c)| format!("{n:>2} {}", hex(*c)))
                .collect::<Vec<_>>()
                .join("  "),
            Row::Sample(parts) => parts.iter().map(|(text, _)| text.as_str()).collect(),
        }
    }
}

/// A detail: its title and its rows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Detail {
    pub title: String,
    pub rows: Vec<Row>,
}

impl Detail {
    /// The detail as plain text, which F1 opens.
    pub fn text(&self) -> String {
        let mut out = self.title.clone();
        out.push_str("\n\n");
        for row in &self.rows {
            out.push_str(row.words().trim_end());
            out.push('\n');
        }
        out
    }
}

pub use vtium_config_core::schemes::change::hex;

/// The detail of `item`, where it is a font set, a color scheme or a
/// pointer theme.
pub fn detail(shared: &Shared, item: &Item, used: &Used) -> Option<Detail> {
    match item {
        Item::FontSet(name) => Some(font_set(shared, name, used)),
        Item::Scheme(s) => scheme(shared, s),
        Item::Pointer(at) => pointer(shared, *at),
        Item::Look(_) | Item::Section => None,
    }
}

/// Where a resource stands, in the words and roles of the marks: active,
/// not active, turned off on purpose, failing the trust rule, or in the
/// person's own folder. The marks are the font states' own words, which
/// every screen shows beside a font, a color scheme or a pointer theme.
pub fn state(shared: &Shared, r: &Resource) -> Vec<(String, Role)> {
    let w = |t: &str, role| (t.to_owned(), role);
    if r.own {
        return vec![w(fontuse::words::NOT_USABLE_YET, Role::Warning)];
    }
    if r.trust.is_err() {
        return vec![
            w(fontuse::words::NOT_ACTIVE_BESIDE, Role::Inactive),
            w(fontuse::words::FAILS_TRUST, Role::Warning),
        ];
    }
    let active = card::active(shared, r);
    let off = matches!(
        r.activation(&shared.document().content().active),
        Activation::Installed(Origin::TurnedOff { .. })
            | Activation::Draft(vtium_config_core::batch::Change::Deactivate)
    );
    let mut out = if active {
        vec![w(fontuse::words::ACTIVE, Role::Active)]
    } else if off {
        vec![w(fontuse::words::TURNED_OFF, Role::Inactive)]
    } else {
        vec![w(fontuse::words::NOT_ACTIVE, Role::Inactive)]
    };
    out.push(w(words::TRUSTED, Role::Row));
    out
}

/// Each of `users` in the words a detail shows it in, `vtium.conf` for
/// the top level.
fn users_words(users: &[Option<String>]) -> Vec<String> {
    users.iter().map(|l| words::user(l.as_deref())).collect()
}

/// The looks of the document that use the resource at `path`, `None` for
/// vtium.conf's top level.
fn uses(shared: &Shared, path: &Path) -> Vec<Option<String>> {
    let folders: Vec<&Path> = shared
        .found
        .palettes
        .folders
        .iter()
        .map(PathBuf::as_path)
        .collect();
    let none = |_: &str| Vec::new();
    batch::uses(
        path,
        shared.document().text(),
        &batch::Places {
            frits: None,
            palettes: &folders,
            vtlook: &none,
        },
    )
    .into_iter()
    .map(|u| u.look)
    .collect()
}

/// The cells a font takes in a font set's detail, before the column of
/// its marks.
const FONT_CELLS: usize = 34;

/// What draws the font set `name`: whether vtium.conf's top-level
/// `font-name` names it, which a terminal draws with when vtium.conf has
/// no look of its look's name, and the looks of the document that draw
/// it, by their own `font-name` or vtium.conf's. A built-in look counts
/// only where the section that adjusts it names the set: it otherwise
/// draws the fonts vtium compiles in, or for `default` vtium.conf's,
/// which the top level already counts.
pub fn set_users(shared: &Shared, name: &str) -> (bool, Vec<String>) {
    let text = shared.document().text();
    let top = vtium_settings::setting(text, vtium_settings::keys::FONT_NAME.name)
        .is_some_and(|v| v == name);
    let looks = list::looks(text)
        .into_iter()
        .filter(|l| match l.builtin {
            Some(_) => l.font_set.as_deref() == Some(name),
            None => card::font_set(shared, l).as_deref() == Some(name),
        })
        .map(|l| l.name)
        .collect();
    (top, looks)
}

/// The detail of the font set `name`.
fn font_set(shared: &Shared, name: &str, used: &Used) -> Detail {
    let (top, looks) = set_users(shared, name);
    let users: Vec<Option<String>> = top
        .then_some(None)
        .into_iter()
        .chain(looks.into_iter().map(Some))
        .collect();
    let mut rows = vec![Row::fact(
        words::USED_BY,
        vec![(words::looks(&users_words(&users)), Role::Row)],
    )];
    let sets = &shared.document().content().font_sets;
    if sets.removed.contains(name) {
        rows.push(Row::in_role(words::REMOVED_AT_SAVE, Role::Warning));
    }
    let reads = sizes::font_set(shared, name);
    rows.push(Row::plain(match &reads {
        Some(Ok(_)) => words::READS.to_owned(),
        Some(Err(why)) => words::does_not_read_why(why),
        None => words::NO_SUCH_SET.to_owned(),
    }));
    rows.push(Row::blank());
    rows.push(Row::in_role(words::FONTS_BY_ROLE, Role::Heading));
    let roles = missing::set_roles(used, name);
    if roles.is_empty() {
        if let Some(Ok(frit)) = &reads {
            // A set without file checks has no expanded layers. Use the same default
            // as the font walk for a layer whose role is unknown.
            let blocks = fontset::parts(&frit.text).blocks;
            let direct = fontuse::direct_roles(
                &blocks,
                &shared.found.fonts,
                &shared.document().content().active,
                |_| SetRole::Fallback,
            );
            for (source, place) in frit.sources.iter().zip(direct) {
                let role = words::role(place);
                rows.push(Row::plain(format!(
                    "  {role:<14}{}",
                    words::named(&source.spelling)
                )));
            }
        }
        if users.is_empty() {
            rows.push(Row::in_role(words::NOT_CHECKED, Role::Dim));
        }
    } else {
        for r in &roles {
            // a long path is cut at its start, so its file name shows, and
            // a blank keeps it apart from the mark's column
            let font = vtium_config_widgets::canvas::tail(&r.font, FONT_CELLS.saturating_sub(1));
            let mut parts = vec![(format!("  {:<14}{font:<FONT_CELLS$}", r.role), Role::Row)];
            if let Some(state) = &r.state {
                parts.extend(missing::state_mark(state));
            }
            rows.push(Row::Text(parts));
        }
        rows.push(Row::blank());
        rows.push(Row::in_role(words::STILL_MISSES, Role::Heading));
        for line in missing::misses_of(&roles) {
            rows.push(Row::plain(format!("  {line}")));
        }
    }
    Detail {
        title: words::font_set_title(name),
        rows,
    }
}

/// The detail of the color scheme `s`: where it comes from, its state,
/// the looks that use it, and its colors as the document gives them. A
/// scheme the document adds, changes or removes says so first.
fn scheme(shared: &Shared, s: &Scheme) -> Option<Detail> {
    let name = schemes::name(shared, s);
    let colors = schemes::colors(shared, s)?;
    let mut rows = Vec::new();
    if let Some(mark) = schemes::mark(shared, s) {
        rows.push(Row::in_role(mark, Role::Warning));
    }
    match s {
        Scheme::BuiltIn(_) => {
            rows.push(Row::fact(
                words::FILE,
                vec![(words::BUILT_IN.to_owned(), Role::Row)],
            ));
            rows.push(Row::fact(
                words::STATE,
                vec![(words::ALWAYS_ACTIVE.to_owned(), Role::Active)],
            ));
        }
        Scheme::Added(n) => {
            rows.push(Row::fact(
                words::FILE,
                vec![(path_text(&schemes::path(shared, n)), Role::Row)],
            ));
            let state = if schemes::active(shared, s) {
                (fontuse::words::ACTIVE.to_owned(), Role::Active)
            } else {
                (fontuse::words::NOT_ACTIVE.to_owned(), Role::Inactive)
            };
            rows.push(Row::fact(words::STATE, vec![state]));
        }
        Scheme::File(at) => {
            let f = shared.found.palettes.files.get(*at)?;
            let r = &f.resource;
            rows.push(Row::fact(
                words::FILE,
                vec![(path_text(&r.path), Role::Row)],
            ));
            rows.push(Row::fact(words::STATE, state(shared, r)));
            if let Err(why) = &r.trust {
                rows.push(Row::fact(words::TRUST, vec![(why.clone(), Role::Warning)]));
            }
        }
    }
    rows.push(Row::fact(
        words::USED_BY,
        vec![(
            words::looks(&users_words(&schemes::users(shared, &name))),
            Role::Row,
        )],
    ));
    rows.push(Row::blank());
    match colors {
        Ok(p) => {
            rows.push(Row::in_role(words::COLORS_HEADING, Role::Heading));
            rows.extend(swatch_rows(&p, 4));
            rows.push(Row::plain(words::fg_bg(&hex(p.fg()), &hex(p.bg()))));
            let scheme = vtium_config_core::preview::SchemeColors::of(&p);
            let rgb = |c: Rgb| ratatui_core::style::Color::Rgb(c.r, c.g, c.b);
            for line in vtium_config_core::preview::words::interface_rows() {
                rows.push(Row::Sample(
                    line.into_iter()
                        .map(|part| {
                            let mut style = part.style;
                            let (fg, bg) = scheme.pair(style, true);
                            // The pair already carries the reversal. Only the
                            // list cursor should mark a row as selected.
                            style.reverse = false;
                            (part.text, style.cell().fg(rgb(fg)).bg(rgb(bg)))
                        })
                        .collect(),
                ));
            }
        }
        Err(why) => rows.push(Row::in_role(words::does_not_read_why(&why), Role::Warning)),
    }
    Some(Detail {
        title: words::scheme_title(&name),
        rows,
    })
}

/// A scheme's 16 colors as rows of `per` swatches, each with its number.
pub fn swatch_rows(p: &Palette, per: u8) -> Vec<Row> {
    let per = per.clamp(1, 16);
    (0u8..16)
        .step_by(usize::from(per))
        .map(|first| {
            Row::Swatches(
                (first..first.saturating_add(per).min(16))
                    .map(|n| (n, p.color(n)))
                    .collect(),
            )
        })
        .collect()
}

/// A path as the screen shows it, with any control character replaced.
fn path_text(path: &Path) -> String {
    vtium_config_widgets::canvas::printable(&path.display().to_string())
}

/// The detail of the pointer theme at `at`.
fn pointer(shared: &Shared, at: usize) -> Option<Detail> {
    let r = shared.found.pointers.get(at)?;
    let folder = r.path.extension().is_none_or(|e| e != "svg");
    let mut rows = vec![Row::fact(
        if folder { words::FOLDER } else { words::FILE },
        vec![(path_text(&r.path), Role::Row)],
    )];
    if folder {
        rows.push(Row::in_role(words::WHOLE_FOLDER, Role::Dim));
    }
    rows.push(Row::fact(words::STATE, state(shared, r)));
    if let Err(why) = &r.trust {
        rows.push(Row::fact(words::TRUST, vec![(why.clone(), Role::Warning)]));
    }
    rows.push(Row::fact(
        words::USED_BY,
        vec![(
            words::looks(&users_words(&uses(shared, &r.path))),
            Role::Row,
        )],
    ));
    if r.trust.is_err() {
        rows.push(Row::blank());
        rows.push(Row::in_role(words::FAILS_COUNTS_MISSING, Role::Dim));
    }
    Some(Detail {
        title: words::pointer_title(&list::pointer_name(&r.name())),
        rows,
    })
}

/// What Space acts on for an item: the file the batch names, whether it
/// is active once the document's own changes count, the looks that draw
/// with it, and why vtium cannot use it, where it cannot.
pub(crate) struct Target {
    pub(crate) path: PathBuf,
    pub(crate) active: bool,
    /// The looks that draw with the file, `None` for vtium.conf's top
    /// level.
    pub(crate) users: Vec<Option<String>>,
    /// Why vtium cannot activate the file: it sits in the person's own
    /// folder, or it fails the trust rule, with the reason where there is
    /// one. `None` where vtium can activate it.
    pub(crate) refused: Option<String>,
}

/// The file Space acts on for `item`: a color scheme file or a pointer
/// theme found on the machine, or a color scheme that only the document
/// adds, whose file is the one Save writes and which nothing refuses.
/// `None` for an item that has no file, such as a built-in scheme.
pub(crate) fn target(shared: &Shared, item: &Item) -> Option<Target> {
    if let Item::Scheme(s @ Scheme::Added(name)) = item {
        return Some(Target {
            path: schemes::path(shared, name),
            active: schemes::active(shared, s),
            users: schemes::users(shared, name),
            refused: None,
        });
    }
    let r = match item {
        Item::Scheme(Scheme::File(at)) => shared.found.palettes.files.get(*at).map(|f| &f.resource),
        Item::Pointer(at) => shared.found.pointers.get(*at),
        _ => None,
    }?;
    Some(Target {
        path: r.path.clone(),
        active: card::active(shared, r),
        users: uses(shared, &r.path),
        refused: (r.own || r.trust.is_err())
            .then(|| r.trust.as_ref().err().cloned().unwrap_or_default()),
    })
}

/// Space on `item`: activates a color scheme file, a color scheme that
/// only the document adds, or a pointer theme that is not active, or
/// deactivates one that is and that no look uses, as one change. A
/// built-in scheme is always active, and a resource that fails the trust
/// rule or sits in the person's own folder cannot be activated; each says
/// so. Deactivating what a look uses first asks a question
/// ([`crate::forms::remove::ask_deactivate`]), so Space leaves such a
/// resource as it is.
pub fn space(shared: &Shared, item: &Item) -> Vec<Command> {
    let say = |line: String| vec![Command::Change(UiChange::Say(Message { line, more: None }))];
    if let Item::Scheme(Scheme::BuiltIn(name)) = item {
        return say(words::always_active(name));
    }
    let Some(t) = target(shared, item) else {
        return Vec::new();
    };
    let name = item.name(shared);
    if let Some(why) = t.refused {
        return vec![Command::Change(UiChange::Say(Message {
            line: words::cannot_activate(&name),
            more: (!why.is_empty()).then_some(why),
        }))];
    }
    let drafted = shared.document().content().active.get(&t.path);
    let (change, edit_name) = if t.active {
        if !t.users.is_empty() {
            return Vec::new();
        }
        match drafted {
            Some(Batch::Activate) => (None, words::deactivated(&name)),
            _ => (Some(Batch::Deactivate), words::deactivated(&name)),
        }
    } else {
        match drafted {
            Some(Batch::Deactivate) => (None, words::activated(&name)),
            _ => (Some(Batch::Activate), words::activated(&name)),
        }
    };
    vec![Command::Change(UiChange::Document(Change::new(
        edit_name,
        Edit::Active {
            path: t.path,
            change,
        },
    )))]
}
