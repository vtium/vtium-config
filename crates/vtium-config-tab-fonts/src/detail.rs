//! A font's full detail, the level Enter opens over the list: every fact
//! as a labelled line, the whole path, each face the font helper found
//! with its format, kind, coverage and sizes, the state and the trust
//! check it fails, where its activation comes from, a duplicate mark and
//! the looks that use it. A long fact wraps under its label, and Up and
//! Down scroll the detail where it is taller than the viewer. Where rows
//! are left below the last one shown, as under the question before a font
//! of your own is installed, that row ends with `…`. The detail changes
//! nothing; only Enter on a font of your own acts, by asking to install
//! it as a system font.
//!
//! References:
//! - ADR-1205 D8: a font's view shows what it covers and the sizes it
//!   supplies.
//! - ADR-1403 D10: a detail is read-only, and Enter on a font from the
//!   person's own folders asks to install it as a system font.
//! - ADR-1403 D11, "Fonts the configuration uses but has not activated":
//!   the marks, and a font that fails the trust rule naming its check.

use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;
use vtium_config_core::batch;
use vtium_config_core::discover::Described;
use vtium_config_core::fontuse::State;
use vtium_config_core::ui::Shared;
use vtium_config_widgets::canvas;
use vtium_config_widgets::roles::Role;

use crate::list::put;
use crate::states::{Item, Known};
use crate::words;

/// One line of the detail before it wraps: its label, or none for a line
/// of its own, and its value with its role.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub label: Option<&'static str>,
    pub value: String,
    pub role: Role,
}

fn entry(label: &'static str, value: impl Into<String>) -> Entry {
    Entry {
        label: Some(label),
        value: value.into(),
        role: Role::Row,
    }
}

fn plain(value: impl Into<String>, role: Role) -> Entry {
    Entry {
        label: None,
        value: value.into(),
        role,
    }
}

/// The detail of `item`: its title, then its labelled lines.
pub fn entries(known: &Known, shared: &Shared, item: Item) -> (String, Vec<Entry>) {
    let Some(at) = known.position(item) else {
        return (String::new(), Vec::new());
    };
    let state = known.state(at);
    let users = words::users(known.users(shared, item), usize::MAX);
    let mut out = Vec::new();
    let title = match item {
        Item::File(i) => {
            let Some(f) = shared.found.fonts.files().get(i) else {
                return (String::new(), out);
            };
            let place = words::place_words(f.place);
            out.push(entry(
                words::D_FILE,
                format!("{}   {place}", f.path().display()),
            ));
            match &f.described {
                None => out.push(plain(words::DESCRIBING, Role::Dim)),
                Some(Described::Font(d)) => {
                    let several = d.faces.len() > 1;
                    for face in &d.faces {
                        if several {
                            out.push(entry(
                                words::D_FACE,
                                words::face_name(&face.family, &face.style),
                            ));
                        }
                        let mut kind = format!(
                            "{}, {}",
                            words::format(d.format),
                            vtium_config_core::found::words::drawn(face.outline, face.monospaced)
                        );
                        if !face.groups.is_empty() {
                            let groups: Vec<&str> = face.groups.iter().map(|g| g.name()).collect();
                            kind.push_str(&words::belongs_to(&groups.join(", ")));
                        }
                        out.push(entry(words::D_KIND, kind));
                        if vtium_config_core::fontset::proportional(face) {
                            out.push(entry("", vtium_config_core::words::PROPORTIONAL));
                        }
                        let covers = words::detail_covers(face.codepoints, &face.scripts);
                        out.push(entry(words::D_COVERS, covers));
                        let strikes: Vec<String> = face
                            .strikes
                            .iter()
                            .map(|s| words::strike(s.width, s.height))
                            .collect();
                        let sizes = words::detail_sizes(face.outline, &strikes);
                        out.push(entry(words::D_SIZES, sizes));
                    }
                }
                Some(Described::NotAFont(why) | Described::Unknown(why)) => {
                    out.push(plain(words::not_described(why), Role::Dim));
                }
            }
            if let Some(state) = state {
                out.push(entry(words::D_STATE, state.words()));
                match state {
                    State::FailsTrust { own: true, .. } => {
                        out.push(entry("", words::OWN_DETAIL));
                    }
                    State::FailsTrust { check, .. } => {
                        out.push(entry(words::D_TRUST, words::fails(check)));
                    }
                    _ => out.push(entry(words::D_TRUST, words::TRUSTED)),
                }
            }
            if shared.document().content().active.get(f.path()).is_some() {
                out.push(entry(words::D_FROM, words::FROM_NOT_SAVED));
            } else if let Some(from) = batch::activated_by(&f.resource.origin) {
                out.push(entry(words::D_FROM, from));
            }
            if let Some(dup) = &f.duplicate {
                out.push(entry(words::D_DUPLICATE, dup.words()));
            }
            out.push(entry(words::D_USED_BY, users));
            if matches!(state, Some(State::FailsTrust { own: false, .. })) {
                out.push(plain("", Role::Row));
                out.push(plain(words::TRUST_RULE, Role::Dim));
            }
            let name = f.resource.name();
            match f.faces().first() {
                Some(face) => {
                    let mut t = format!("{name} · {}", words::face_name(&face.family, &face.style));
                    if let Some(v) = &face.version {
                        t.push_str(&words::version(v));
                    }
                    t
                }
                None => name,
            }
        }
        Item::BuiltIn(name) => {
            out.push(entry(words::D_KIND, words::BUILT_IN_KIND));
            out.push(entry(words::D_STATE, words::ALWAYS.0));
            out.push(entry("", words::BUILT_IN_STATE));
            name.to_owned()
        }
        Item::Named(u) => {
            let Some(font) = known.used().fonts.get(u) else {
                return (String::new(), out);
            };
            out.push(entry(words::D_NAMED, font.named.clone()));
            if let Some(path) = &font.path {
                out.push(entry(words::D_FILE, path.display().to_string()));
            }
            out.push(entry(words::D_STATE, font.state.words()));
            if let Some(why) = font.state.reason() {
                out.push(entry("", why));
            }
            out.push(entry(words::D_USED_BY, users));
            known
                .fields
                .get(at)
                .map_or_else(|| font.name(), |f| f[0].clone())
        }
    };
    (title, out)
}

/// The detail's rows in a viewer `width` cells wide: the title, a blank,
/// then each entry wrapped under its label.
pub fn rows(title: &str, entries: &[Entry], width: usize) -> Vec<(String, Role)> {
    let mut out = vec![
        (format!(" {title}"), Role::Heading),
        (String::new(), Role::Row),
    ];
    let indent = 3 + words::DETAIL_LABEL;
    for e in entries {
        let (lead, room) = match e.label {
            Some(label) => (
                format!("   {label:<width$}", width = words::DETAIL_LABEL),
                width.saturating_sub(indent).max(8),
            ),
            None => (" ".to_owned(), width.saturating_sub(2).max(8)),
        };
        let wrapped = canvas::wrap(&e.value, room, usize::MAX);
        if wrapped.is_empty() {
            out.push((lead.trim_end().to_owned(), e.role));
            continue;
        }
        for (i, part) in wrapped.into_iter().enumerate() {
            let pad = if i == 0 {
                lead.clone()
            } else {
                " ".repeat(canvas::cells(&lead))
            };
            out.push((format!("{pad}{part}"), e.role));
        }
    }
    out
}

/// The first row the detail can scroll to: the title stays, and the rows
/// under it scroll as far as the last one shows.
pub fn last_top(rows: usize, height: usize) -> usize {
    rows.saturating_sub(height.max(1))
}

/// Draws the detail's `rows` in `rect`, from `top`, its title kept at the
/// top. Where rows are left below the last one `rect` holds, that one
/// ends with `…`.
pub fn draw(rows: &[(String, Role)], top: usize, buf: &mut Buffer, rect: Rect, color: bool) {
    let height = usize::from(rect.height);
    let width = usize::from(rect.width);
    let below = rows.len().saturating_sub(top) > height;
    let shown = rows
        .iter()
        .take(1)
        .chain(rows.iter().skip(1).skip(top))
        .take(height);
    for (i, (text, role)) in shown.enumerate() {
        let Ok(dy) = u16::try_from(i) else { break };
        let y = rect.y.saturating_add(dy);
        let text = if below && i.saturating_add(1) == height {
            cut(text, width)
        } else {
            canvas::fit(text, width)
        };
        put(
            buf,
            rect.x,
            y,
            &text,
            role.style(color).cell(),
            rect.right(),
        );
    }
}

/// `text` in `width` cells, ending with `…` to say that rows are left
/// below it.
fn cut(text: &str, width: usize) -> String {
    let mut line = canvas::fit(&format!("{text} …"), width);
    if !line.ends_with('…') {
        line.pop();
        line.push('…');
    }
    line
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rows of `buf` as text, their trailing spaces cut.
    fn text(buf: &Buffer) -> Vec<String> {
        let a = buf.area;
        (a.y..a.bottom())
            .map(|y| {
                let row: String = (a.x..a.right())
                    .map(|x| buf.cell((x, y)).map_or(" ", |c| c.symbol()))
                    .collect();
                row.trim_end().to_owned()
            })
            .collect()
    }

    fn five() -> Vec<(String, Role)> {
        ["Title", "", "one", "two", "three"]
            .iter()
            .map(|t| ((*t).to_owned(), Role::Row))
            .collect()
    }

    #[test]
    fn the_last_row_shown_ends_with_an_ellipsis_where_rows_are_left_below() {
        let rect = Rect::new(0, 0, 20, 4);
        let mut buf = Buffer::empty(rect);
        draw(&five(), 0, &mut buf, rect, false);
        assert_eq!(text(&buf), ["Title", "", "one", "two …"]);
    }

    #[test]
    fn a_detail_that_fits_ends_with_no_ellipsis() {
        let rect = Rect::new(0, 0, 20, 5);
        let mut buf = Buffer::empty(rect);
        draw(&five(), 0, &mut buf, rect, false);
        assert_eq!(text(&buf), ["Title", "", "one", "two", "three"]);
        // scrolled to its foot, the title stays and the rest fits
        let rect = Rect::new(0, 0, 20, 4);
        let mut buf = Buffer::empty(rect);
        draw(&five(), 1, &mut buf, rect, false);
        assert_eq!(text(&buf), ["Title", "one", "two", "three"]);
    }
}
