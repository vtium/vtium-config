//! The highlighted row's facts, beside the list: a font's file, folder,
//! kind, coverage, sizes, state and trust, where its activation comes
//! from, a duplicate mark and the looks that use it. On a family the
//! facts give its kind, class, styles, files, mark, trust and users, and
//! what Space does to it; on bitmap, outline or a class, how many fonts
//! and families it holds and why Space does nothing there. On the filter
//! line the facts say what the filters do, and on the configuration's own
//! row they list what Activate needed fonts would activate and what it leaves.
//!
//! Each fact is one line, cut where the pane is narrower than the fact,
//! and F1 opens the facts uncut. The same lines serve the pane and F1, so
//! the two never disagree.
//!
//! The line beside the preview follows the facts after a blank row,
//! wrapped to the pane, as the catalog's Fonts screens draw it: what the
//! picture shows, or where this terminal shows no pictures, what the font
//! is at the size. F1 opens its full text after the facts.
//!
//! References:
//! - ADR-1403 D11, "The tabs' layouts", the Fonts bullet: the facts
//!   beside the list, and moving through the fonts shows each one's
//!   facts without Enter.
//! - ADR-1403 D11, "Fonts the configuration uses but has not activated":
//!   the marks, and the fonts Activate needed fonts leaves, named apart.
//! - ADR-1205 D4, as amended on 2026-11-27: the line that says which
//!   list activates a package's font.
//! - crates/AGENTS.md, "Strings on screen", rule 7: one line where a
//!   paragraph was, the rest behind F1.
//! - ADR-1201 D4: the line beside the picture of the console.
//! - ADR-1205 D2: Space at a family or a style, never a whole group.

use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;
use vtium_config_core::batch;
use vtium_config_core::discover::Described;
use vtium_config_core::fontuse::State;
use vtium_config_core::found::fonts::Filter;
use vtium_config_core::ui::Shared;
use vtium_config_widgets::canvas;
use vtium_config_widgets::roles::Role;

use crate::act::Space;
use crate::active;
use crate::list::{self, Sel, put_spans};
use crate::states::{Item, Known};
use crate::tree::{Level, Top};
use crate::words;

/// One line of the facts: its spans, each with its role.
pub type FactLine = Vec<(String, Role)>;

/// A labelled fact: the label padded to its column, then the value.
fn fact(label: &str, value: impl Into<String>) -> FactLine {
    vec![
        (format!("{label:<width$}", width = words::LABEL), Role::Dim),
        (value.into(), Role::Row),
    ]
}

/// A line that goes on from the fact above it, under its value.
fn more(value: impl Into<String>, role: Role) -> FactLine {
    vec![(" ".repeat(words::LABEL), Role::Row), (value.into(), role)]
}

/// The mark of `state` as a fact.
fn state_fact(state: &State) -> FactLine {
    let mut line = vec![(
        format!("{:<width$}", words::STATE, width = words::LABEL),
        Role::Dim,
    )];
    line.extend(state.mark().into_iter().map(|(w, r)| (w.to_owned(), r)));
    line
}

/// The facts of `sel`, where Space does `space`, among the fonts for text
/// where `text` says so.
pub fn lines(
    known: &Known,
    shared: &Shared,
    sel: Sel,
    space: &Space,
    width: usize,
    filter: Filter,
    mode: crate::list::Organization,
) -> Vec<FactLine> {
    if filter == Filter::Text
        && let Sel::Node(id) = sel
        && let Some(row) = known.text_row(id)
    {
        return text_family(known, shared, row, space, width);
    }
    match sel {
        Sel::Filter => {
            let fonts = &shared.found.fonts;
            let mut out: Vec<FactLine> = Vec::new();
            for l in words::filter_facts(fonts.waiting().count(), filter, mode) {
                for part in canvas::wrap(&l, width.max(8), usize::MAX) {
                    out.push(vec![(part, Role::Row)]);
                }
            }
            if let Some(note) = &fonts.note {
                out.push(Vec::new());
                out.push(vec![(note.clone(), Role::Warning)]);
            }
            out
        }
        Sel::Group(branch) => {
            let mut out = vec![vec![(branch.heading(), Role::Heading)]];
            out.push(vec![(words::SECTION_HINT.to_owned(), Role::Dim)]);
            if matches!(branch, list::Branch::Group {root, child} if child.unwrap_or(root) == Filter::Cjk)
            {
                out.push(vec![(words::CJK_HINT.to_owned(), Role::Row)]);
            }
            let scripts = branch.scripts(known, shared);
            if !scripts.is_empty() {
                out.push(Vec::new());
                for part in canvas::wrap(&scripts, width.max(8), usize::MAX) {
                    out.push(vec![(part, Role::Row)]);
                }
            }
            out
        }
        Sel::Files => vec![vec![(words::FILE_HINT.to_owned(), Role::Dim)]],
        Sel::Activate => activate(known),
        Sel::Hidden => vec![vec![(words::HIDDEN_GROUP.to_owned(), Role::Dim)]],
        Sel::Node(id) => known
            .node_entry(id)
            .map_or_else(Vec::new, |e| node(known, shared, e, space, width)),
        Sel::Item(item) => font(known, shared, item, width, false),
        Sel::Active(item) => font(known, shared, item, width, true),
    }
}

/// The facts of a family among the fonts for text, enough to decide what
/// to do with it: its styles, its state in one word, the looks that use
/// it, and what Space does. Its card and the tree by file type give the
/// rest.
fn text_family(
    known: &Known,
    shared: &Shared,
    row: &crate::text::TextRow,
    space: &Space,
    width: usize,
) -> Vec<FactLine> {
    let mut out: Vec<FactLine> = vec![vec![(row.family.name.clone(), Role::Heading)], Vec::new()];
    let styles = row.styles(known);
    if !styles.is_empty() {
        out.push(fact(words::STYLES, styles));
    }
    out.push(vec![
        (
            format!("{:<width$}", words::STATE, width = words::LABEL),
            Role::Dim,
        ),
        (
            row.label(shared).to_owned(),
            crate::card::state_role(row.state),
        ),
    ]);
    let reserved = row.reserved(shared);
    if reserved {
        out.push(vec![(words::RESERVED_FONT.to_owned(), Role::Dim)]);
    }
    let mut users = Vec::new();
    for &at in &row.items {
        if let Some(&item) = known.items.get(at) {
            for u in known.users(shared, item) {
                if !users.contains(u) {
                    users.push(u.clone());
                }
            }
        }
    }
    out.push(fact(words::USED_BY, words::users(&users, 3)));
    out.push(Vec::new());
    if row.hidden(shared) {
        out.push(vec![(words::SHOW_HINT.to_owned(), Role::Dim)]);
        return out;
    }
    let hint = match (space, row.pending_copy(shared)) {
        (Space::Changes(files), _) if !files.home.is_empty() => words::INSTALL_HINT,
        (_, Some((_, hint))) => hint,
        (Space::Changes(files), _)
            if files.deactivate && row.state == vtium_config_core::fontpick::FontState::Ready =>
        {
            words::AVAILABLE
        }
        (Space::Changes(files), _) => words::family_hint(files.deactivate),
        (Space::Off(m) | Space::Why(m), _) => &m.line,
    };
    for part in canvas::wrap(hint, width.max(8), usize::MAX) {
        out.push(vec![(part, Role::Dim)]);
    }
    out.push(vec![(words::CARD_HINT.to_owned(), Role::Dim)]);
    if !reserved {
        out.push(vec![(words::HIDE_HINT.to_owned(), Role::Dim)]);
    }
    out
}

/// The facts of the node at the entry `e`: a family's, or a group's.
fn node(known: &Known, shared: &Shared, e: usize, space: &Space, width: usize) -> Vec<FactLine> {
    let Some(n) = known.node(e) else {
        return Vec::new();
    };
    let (fonts, active) = known.counts_of.get(e).copied().unwrap_or((0, 0));
    let over: Vec<&str> = known
        .tree
        .over(&known.layout, e)
        .iter()
        .rev()
        .filter_map(|&p| known.node(p).map(|n| n.name.as_str()))
        .collect();
    let mut out: Vec<FactLine> = vec![vec![(n.name.clone(), Role::Heading)], Vec::new()];
    if n.level != Level::Family {
        if let Some(item @ Item::BuiltIn(_)) = known.node_sample(e) {
            return font(known, shared, item, width, false);
        }
        if !over.is_empty() {
            out.push(fact(words::KIND, over.join(" › ")));
        }
        if n.level == Level::Top(Top::Active) {
            out.push(fact(words::FONTS_LABEL, words::files(fonts)));
            out.push(fact(words::FAMILIES, words::families(n.families)));
            out.push(Vec::new());
            for part in canvas::wrap(words::ACTIVE_FACTS, width.max(8), usize::MAX) {
                out.push(vec![(part, Role::Dim)]);
            }
            return out;
        }
        if fonts > 0 {
            out.push(fact(words::FONTS_LABEL, words::count(fonts, active)));
        }
        if matches!(n.level, Level::Top(Top::Kind(_)) | Level::Class(_)) {
            out.push(fact(words::FAMILIES, words::families(n.families)));
        }
        out.push(Vec::new());
        for part in canvas::wrap(words::GROUP_SPACE, width.max(8), usize::MAX) {
            out.push(vec![(part, Role::Dim)]);
        }
        return out;
    }
    if let [kind, class] = over.as_slice() {
        out.push(fact(words::KIND, (*kind).to_owned()));
        out.push(fact(words::CLASS, (*class).to_owned()));
    }
    if !n.styles.is_empty() {
        out.push(fact(words::STYLES, n.styles.join(", ")));
    }
    out.push(fact(words::FILES, words::files(fonts)));
    let mut state = vec![(
        format!("{:<width$}", words::STATE, width = words::LABEL),
        Role::Dim,
    )];
    state.extend(list::family_mark(known, e));
    out.push(state);
    // under Active fonts, the source the family's styles share
    if known.tree.in_active(&known.layout, e) {
        let mut sources = known
            .tree
            .under(&known.layout, e)
            .into_iter()
            .filter_map(|at| known.source(at));
        if let Some(first) = sources.next()
            && sources.all(|s| s == first)
            && let Some(from) = words::source_from(first)
        {
            out.push(fact(words::FROM, from));
        }
    }
    let untrusted = match space {
        Space::Changes(files) => files.untrusted.len(),
        _ => known
            .tree
            .under(&known.layout, e)
            .iter()
            .filter(|&&at| matches!(known.state(at), Some(State::FailsTrust { own: false, .. })))
            .count(),
    };
    // a family in the home folder is no trust problem: it needs an
    // install for everyone, which Space's hint below offers
    if matches!(space, Space::Changes(files) if !files.home.is_empty()) && untrusted == 0 {
        out.push(more(
            vtium_config_core::fontuse::words::HOME_DRAWS,
            Role::Row,
        ));
    } else {
        let trust = if untrusted == 0 {
            words::TRUSTED.to_owned()
        } else {
            words::fail_trust(untrusted)
        };
        out.push(fact(words::TRUST, trust));
    }
    let mut users = Vec::new();
    for at in known.tree.under(&known.layout, e) {
        if let Some(&item) = known.items.get(at) {
            for u in known.users(shared, item) {
                if !users.contains(u) {
                    users.push(u.clone());
                }
            }
        }
    }
    out.push(fact(words::USED_BY, words::users(&users, 3)));
    let hint = match space {
        Space::Changes(files) if !files.home.is_empty() => words::INSTALL_HINT.to_owned(),
        Space::Changes(files) => words::family_hint(files.deactivate).to_owned(),
        Space::Off(m) | Space::Why(m) => m.line.clone(),
    };
    out.push(Vec::new());
    out.push(vec![(hint, Role::Dim)]);
    out
}

/// What Activate needed fonts activates, what it leaves off on purpose, and
/// what it cannot activate, with why.
fn activate(known: &Known) -> Vec<FactLine> {
    let (mark, role) = vtium_config_core::fontuse::NOT_ALL_ACTIVE;
    let mut out: Vec<FactLine> = vec![vec![(mark.to_owned(), role)], Vec::new()];
    let mut group = |title: &str, fonts: Vec<FactLine>| {
        if fonts.is_empty() {
            return;
        }
        out.push(vec![(title.to_owned(), Role::Heading)]);
        out.extend(fonts);
        out.push(Vec::new());
    };
    let named = |pick: &dyn Fn(&State) -> bool| -> Vec<FactLine> {
        known
            .used()
            .fonts
            .iter()
            .filter(|f| pick(&f.state))
            .map(|f| {
                let name = f.name();
                let name = name.strip_prefix("font:").unwrap_or(&name);
                let mut line = vec![(format!("  {name}"), Role::Row)];
                if let Some(why) = f.state.reason() {
                    line.push((format!(": {why}"), Role::Dim));
                }
                line
            })
            .collect()
    };
    group(words::ACTIVATES, named(&|s: &State| *s == State::NotActive));
    group(
        words::STAYS_OFF,
        named(&|s: &State| matches!(s, State::TurnedOff(_))),
    );
    group(
        words::CANNOT,
        named(&|s: &State| {
            s.reason().is_some() && !matches!(s, State::FailsTrust { own: true, .. })
        }),
    );
    // the fonts in the home folder, each once however many files it has,
    // and what they need, once
    let home = known.used().in_home();
    if !home.is_empty() {
        out.push(vec![(words::IN_HOME.to_owned(), Role::Heading)]);
        out.extend(
            home.into_iter()
                .map(|f| vec![(format!("  {f}"), Role::Row)]),
        );
        out.push(vec![(words::HOME_LIST.to_owned(), Role::Dim)]);
        out.push(Vec::new());
    }
    if known.counts().not_active > 0 {
        out.push(vec![(words::ACTIVATE_FOOT.to_owned(), Role::Dim)]);
    }
    out
}

/// A font's facts, `width` cells wide. Under Active fonts, where
/// `listed`, the facts name where its activation comes from in full and
/// what changes it, and a font of your own that the document installs
/// shows its system copy's file and folder.
fn font(known: &Known, shared: &Shared, item: Item, width: usize, listed: bool) -> Vec<FactLine> {
    let Some(at) = known.position(item) else {
        return Vec::new();
    };
    let state = known.state(at);
    let users = known.users(shared, item);
    let mut out: Vec<FactLine> = Vec::new();
    match item {
        Item::File(i) => {
            let Some(f) = shared.found.fonts.files().get(i) else {
                return out;
            };
            let name = f.resource.name();
            let title = f.faces().first().map_or_else(
                || name.clone(),
                |face| words::face_name(&face.family, &face.style),
            );
            out.push(vec![(title, Role::Heading)]);
            out.push(Vec::new());
            let shown = if listed {
                active::shown_path(shared, f)
            } else {
                f.path().to_path_buf()
            };
            let name = shown
                .file_name()
                .map_or(name, |n| n.to_string_lossy().into_owned());
            out.push(fact(words::FILE, name));
            let folder = shown
                .parent()
                .map(|p| p.display().to_string())
                .unwrap_or_default();
            out.push(fact(words::FOLDER, folder));
            match &f.described {
                None => out.push(vec![(words::DESCRIBING.to_owned(), Role::Dim)]),
                Some(Described::Font(d)) => {
                    if let Some(face) = d.faces.first() {
                        let mut kind =
                            vtium_config_core::found::words::drawn(face.outline, face.monospaced);
                        for g in &face.groups {
                            kind.push_str(", ");
                            kind.push_str(g.name());
                        }
                        out.push(fact(words::KIND, kind));
                        if vtium_config_core::fontset::proportional(face) {
                            for part in canvas::wrap(
                                vtium_config_core::words::PROPORTIONAL,
                                width.max(8),
                                usize::MAX,
                            ) {
                                out.push(vec![(part, Role::Dim)]);
                            }
                        }
                        out.push(fact(words::COVERAGE, words::covers(&face.scripts)));
                        let strikes: Vec<String> = face
                            .strikes
                            .iter()
                            .map(|s| words::strike(s.width, s.height))
                            .collect();
                        out.push(fact(words::SIZES, words::sizes(face.outline, &strikes)));
                    }
                }
                Some(Described::NotAFont(why) | Described::Unknown(why)) => {
                    out.push(vec![(words::not_described(why), Role::Dim)]);
                }
            }
            if let Some(state) = state {
                out.push(state_fact(state));
                match state {
                    State::FailsTrust { own: true, .. } => {
                        out.push(more(words::OWN_STATE, Role::Row));
                    }
                    State::FailsTrust { check, .. } => {
                        out.push(fact(words::TRUST, words::fails(check)));
                    }
                    _ => out.push(fact(words::TRUST, words::TRUSTED)),
                }
            }
            let changed = shared.document().content().active.get(f.path()).is_some();
            let source = known.source(at).filter(|_| listed);
            if let Some(source) = source {
                if let Some(from) = words::source_from(source) {
                    out.push(fact(words::FROM, from));
                }
            } else if changed {
                out.push(more(words::CHANGED_NOT_SAVED, Role::NotSaved));
            } else if let Some(from) = batch::activation_source(&f.resource.origin) {
                // the state line already says active or not
                out.push(fact(words::FROM, from));
            }
            if let Some(dup) = &f.duplicate {
                out.push(fact(words::DUPLICATE, dup.words()));
            }
            out.push(fact(words::USED_BY, words::users(users, 3)));
            if let Some(source) = source {
                out.push(Vec::new());
                for part in canvas::wrap(&words::source_hint(source), width.max(8), usize::MAX) {
                    out.push(vec![(part, Role::Dim)]);
                }
                return out;
            }
            let hint = match state {
                Some(State::FailsTrust { own: true, .. }) => Some(words::INSTALL_HINT.to_owned()),
                Some(State::NotActive) if !users.is_empty() => {
                    Some(words::ACTIVATE_HINT.to_owned())
                }
                Some(State::NotActive | State::TurnedOff(_)) => Some(words::SPACE_HINT.to_owned()),
                _ => None,
            };
            if let Some(hint) = hint {
                out.push(Vec::new());
                out.push(vec![(hint, Role::Dim)]);
            }
        }
        Item::BuiltIn(name) => {
            out.push(vec![(name.to_owned(), Role::Heading)]);
            out.push(Vec::new());
            out.push(fact(words::KIND, words::BUILT_IN_KIND));
            let mut line = vec![(
                format!("{:<width$}", words::STATE, width = words::LABEL),
                Role::Dim,
            )];
            line.push((words::ALWAYS.0.to_owned(), words::ALWAYS.1));
            out.push(line);
            out.push(more(words::BUILT_IN_STATE, Role::Row));
            if listed {
                out.push(fact(words::FROM, words::BUILT_IN_FROM));
                out.push(Vec::new());
                for part in canvas::wrap(words::BUILT_IN_HINT, width.max(8), usize::MAX) {
                    out.push(vec![(part, Role::Dim)]);
                }
            }
        }
        Item::Named(u) => {
            let Some(font) = known.used().fonts.get(u) else {
                return out;
            };
            let title = known
                .fields
                .get(at)
                .map_or_else(|| font.name(), |f| f[0].clone());
            out.push(vec![(title, Role::Heading)]);
            out.push(Vec::new());
            out.push(fact(words::NAMED, font.named.clone()));
            if let Some(path) = &font.path {
                out.push(fact(words::FILE, path.display().to_string()));
            }
            out.push(state_fact(&font.state));
            if let Some(why) = font.state.reason() {
                out.push(more(why, Role::Row));
            }
            if let Some(from) = known
                .source(at)
                .filter(|_| listed)
                .and_then(words::source_from)
            {
                out.push(fact(words::FROM, from));
            }
            out.push(fact(words::USED_BY, words::users(users, 3)));
            if font.state == State::Missing {
                // the hint says what to do, so it wraps rather than being
                // cut at the edge
                out.push(Vec::new());
                for part in
                    canvas::wrap(&words::missing_hint(&font.named), width.max(8), usize::MAX)
                {
                    out.push(vec![(part, Role::Dim)]);
                }
            }
        }
    }
    out
}

/// `lines` wrapped in `width` cells, so a fact, a reason or a hint ends
/// with its last word: a line of a label and a value goes on under the
/// value, and a line of one span under its own first character.
///
/// References:
/// - The UI spec's every-screen.md, rules 15 and 16: a text wraps inside
///   its column, and a message never ends in an ellipsis.
pub fn wrapped(lines: Vec<FactLine>, width: usize) -> Vec<FactLine> {
    lines
        .into_iter()
        .flat_map(|line| {
            // under a label's value, or two cells in from where the line
            // starts, as under a font's name
            let indent = match line.as_slice() {
                [(label, _), _, ..] if canvas::cells(label) == words::LABEL => words::LABEL,
                [(text, _), ..] => match text.chars().take_while(|c| *c == ' ').count() {
                    0 => 0,
                    n => n.saturating_add(2),
                },
                [] => 0,
            };
            canvas::wrap_spans(line, width, indent)
        })
        .collect()
}

/// The text of `line`, its spans joined.
pub fn text(line: &FactLine) -> String {
    line.iter().map(|(t, _)| t.as_str()).collect()
}

/// Whether any of `lines` is wider than `cells`, so the pane wraps it.
pub fn cut(lines: &[FactLine], cells: usize) -> bool {
    lines.iter().any(|l| canvas::cells(&text(l)) > cells)
}

/// The line beside the preview, `caption`, and then `marks`, what grey
/// characters and boxes mean where the picture draws them, each wrapped
/// to `rect`'s width, after `lines` and a blank row, as far as the pane's
/// rows reach.
pub fn draw_caption(
    (caption, marks): (&str, Option<&str>),
    lines: &[FactLine],
    buf: &mut Buffer,
    rect: Rect,
    color: bool,
) {
    let style = Role::Row.style(color).cell();
    let first = lines.len().saturating_add(1);
    let width = usize::from(rect.width);
    let parts = canvas::wrap(caption, width, usize::MAX).into_iter().chain(
        marks
            .into_iter()
            .flat_map(|m| canvas::wrap(m, width, usize::MAX)),
    );
    for (i, part) in parts.enumerate() {
        let Ok(dy) = u16::try_from(first.saturating_add(i)) else {
            break;
        };
        if dy >= rect.height {
            break;
        }
        buf.set_stringn(
            rect.x,
            rect.y.saturating_add(dy),
            part,
            usize::from(rect.width),
            style,
        );
    }
}

/// Draws `lines` in `rect`, each cut at the pane's right edge.
pub fn draw(lines: &[FactLine], buf: &mut Buffer, rect: Rect, color: bool) {
    for (i, line) in lines.iter().take(usize::from(rect.height)).enumerate() {
        let Ok(dy) = u16::try_from(i) else { break };
        let y = rect.y.saturating_add(dy);
        put_spans(buf, (rect.x, y), line, None, color, rect.right());
    }
}
