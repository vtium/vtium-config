//! The tab's screens: the list with the highlighted item's card or facts
//! beside it above the preview; a look's card over the viewer, with the
//! list box under a line; what a look still misses; and a detail. Each
//! screen keeps every fact the old screen showed, one line where a
//! paragraph was, and the rest behind F1 or the detail. This module also
//! says where each part went, for clicks, and gives F1's text and Find's
//! items.
//!
//! References:
//! - ADR-1403 D11, "The tabs' layouts", the Looks bullet: the card beside the list, above the preview, and on another item the facts its detail lists.
//! - ADR-1403 D11, "F1, help for what is highlighted": the full text behind a line the screen cut.
//! - crates/AGENTS.md, "Strings on screen", rules 7 and 8: one line where a paragraph was, and every key in brackets.

use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;
use ratatui_core::style::Color as Cell;
use ratatui_core::terminal::Frame;
use vtium_config_core::fontuse::{State, Used};
use vtium_config_core::preview::{self, console};
use vtium_config_core::ui::Shared;
use vtium_config_widgets::canvas;
use vtium_config_widgets::roles::Role;
use vtium_config_widgets::tab::{FindItem, Tab};

use crate::card::{self, Line};
use crate::draw::{self, Panes, put, put_parts};
use crate::list::{self, Item, Look, Row};
use crate::missing::{self, RoleRow};
use crate::resources::{self, Detail, Row as DetailRow};
use crate::{Card, CardOpen, Looks, Open, Places, words};

/// The columns of a card line's label.
const LABEL: usize = 15;

/// The first row of a detail's rows, below its title and a blank row.
const LINES_AT: u16 = 2;

/// The card's first row of lines, below its title: the first line, Used
/// by, names the display groups that use the look.
const CARD_LINES_AT: u16 = 1;

/// The rows a card's lines take, from its first line's row, while More
/// details is open where `more` is set.
fn lines_rows(more: bool) -> u16 {
    u16::try_from(Line::shown(more).len()).unwrap_or(u16::MAX)
}

/// The card's row of "Fonts by role" while More details is open, below
/// the lines, the caption and the line that says whether the look's fonts
/// are active.
fn roles_at() -> u16 {
    CARD_LINES_AT
        .saturating_add(lines_rows(true))
        .saturating_add(2)
}

/// The fewest rows inside the card's sample box worth drawing it for.
const SAMPLE_MIN: u16 = 3;

/// Draws the tab's screen in `area`.
pub fn draw(tab: &Looks, shared: &Shared, frame: &mut Frame<'_>, area: Rect) {
    let buf = frame.buffer_mut();
    let color = tab.color;
    match &tab.open {
        Open::Nothing => list_screen(tab, shared, buf, area),
        Open::Card(c) => match &c.open {
            CardOpen::Missing { top } => misses_screen(tab, shared, c, *top, buf, area),
            CardOpen::Picker => {
                let cursor =
                    crate::picker::draw(&tab.picker(shared), shared, &c.name, buf, area, color);
                let panes = crate::picker::panes(area);
                look_preview(tab, shared, buf, &panes, words::FONT_PICTURE_TITLE);
                if let Some(at) = cursor {
                    frame.set_cursor_position(at);
                }
            }
            _ => {
                let cursor = card_screen(tab, shared, c, buf, area);
                if let CardOpen::List { list, line } = &c.open
                    && let Some(look) = list::look(shared.document().text(), &c.name)
                {
                    let choices = card::choices(shared, &look, *line);
                    let rect = list_box_rect(c, list, &choices, area);
                    list.draw(&choices, buf, rect, color);
                    if *line == Line::Size {
                        sizes_beside(shared, rect, buf, area, color);
                    }
                }
                if let Some(at) = cursor {
                    frame.set_cursor_position(at);
                }
            }
        },
        Open::Detail { item, top } => {
            let used = shared.fonts.used();
            if let Some(d) = resources::detail(shared, item, used) {
                detail_screen(&d, *top, buf, area, color);
            }
        }
    }
}

/// The list's rows, the offset that keeps the highlight in sight, and
/// the items.
fn list_rows(tab: &Looks, shared: &Shared, area: Rect) -> (Vec<Item>, Vec<Row>, usize) {
    let items = list::items(shared);
    let rows = list::rows(&items, tab.filter.as_ref(), tab.parts);
    let at = rows
        .iter()
        .position(|r| *r == Row::Item(tab.highlight.get()));
    let height = usize::from(Panes::of(area).list.height);
    let mut offset = list::settled(at, tab.offset, height, rows.len());
    // a look's line of its font and size stays in sight under its name
    if let Some(at) = at
        && rows.get(at.saturating_add(1)) == Some(&Row::Detail(tab.highlight.get()))
        && at.saturating_add(1) >= offset.saturating_add(height)
    {
        offset = offset.saturating_add(1);
    }
    (items, rows, offset)
}

/// The first row of the list the tab shows in `area`, which the tab takes
/// as its own after the highlight moved.
pub fn settled_offset(tab: &Looks, shared: &Shared, area: Rect) -> usize {
    list_rows(tab, shared, area).2
}

/// The list screen: the list, the rule, and at the right the highlighted
/// item's card or facts above the preview.
pub(crate) fn list_screen(tab: &Looks, shared: &Shared, buf: &mut Buffer, area: Rect) {
    let color = tab.color;
    let panes = Panes::of(area);
    let (items, rows, offset) = list_rows(tab, shared, area);
    let used = shared.fonts.used();
    let text = shared.document().text();
    let console = list::console_look(shared);
    let marks = |name: &str| {
        list::look(text, name).and_then(|look| {
            list::look_mark(shared, &look, console.as_deref(), missing::mark(used, name))
        })
    };
    let details = |name: &str| {
        list::look(text, name).map_or_else(String::new, |look| {
            let points = look
                .size
                .clone()
                .or_else(|| card::top(shared, "font-size"))
                .and_then(|s| s.parse::<u32>().ok())
                .unwrap_or(0);
            words::size_and_font(points, &card::shown(shared, &look, Line::Font))
        })
    };
    let highlight = rows
        .contains(&Row::Item(tab.highlight.get()))
        .then_some(tab.highlight.get());
    list::Pane {
        shared,
        items: &items,
        rows: &rows,
        highlight,
        offset,
        marks: &marks,
        details: &details,
        open: tab.parts,
    }
    .draw(buf, panes.list, color);
    draw::rule(buf, panes.rule, color);
    let Some(item) = highlight.and_then(|h| items.get(h)) else {
        if let Some(f) = &tab.filter {
            put(
                buf,
                panes.card.x,
                panes.card.y,
                &words::no_match(f.entry()),
                Role::Dim.style(color).cell(),
                panes.card,
            );
        }
        return;
    };
    match item {
        Item::Look(name) => {
            if let Some(look) = list::look(shared.document().text(), name) {
                side_card(shared, &look, used, buf, panes.card, color);
                look_preview(tab, shared, buf, &panes, words::LOOK_PICTURE_TITLE);
                caption(shared, Some(size_line(shared)), buf, &panes, color);
            }
        }
        Item::Section => {}
        _ => {
            let Some(d) = resources::detail(shared, item, used) else {
                return;
            };
            side_facts(&d, buf, panes.card, color);
            match item {
                Item::FontSet(_) => {
                    look_preview(tab, shared, buf, &panes, words::SET_PICTURE_TITLE);
                    caption(shared, None, buf, &panes, color);
                }
                Item::Scheme(_) => {
                    if let Some(rect) = panes.preview {
                        scheme_box(&d, buf, rect, color);
                    }
                }
                Item::Pointer(at) => {
                    if let Some(r) = shared.found.pointers.get(*at)
                        && let Some(rect) = panes.preview
                    {
                        pointers_box(shared, &r.path, buf, rect, color);
                    }
                    caption(shared, None, buf, &panes, color);
                }
                _ => {}
            }
        }
    }
}

/// The preview's box under the card: where this terminal shows
/// pictures, the place the picture of the sample drawn with the look goes,
/// titled `drawn`, which the shell draws there, in a vtium console too.
/// Where it shows none, the console's
/// own text in its font in a vtium console, and elsewhere an empty box,
/// whose line says why. With `p`, the picture of the console, as the
/// console's own text in a vtium console.
///
/// References:
/// - ADR-1403 D11, "The tabs' layouts", the Looks bullet's note of 2026-12-02: the preview is a picture drawn with the look.
fn look_preview(tab: &Looks, shared: &Shared, buf: &mut Buffer, panes: &Panes, drawn: &str) {
    let Some(rect) = panes.preview else { return };
    let Some(preview) = tab.preview(shared) else {
        return;
    };
    let pictured = preview.pictured(shared);
    let in_console = preview::text_preview(&shared.console) && !pictured;
    let title = if tab.picture {
        words::PICTURE_TITLE
    } else if pictured && preview.in_document.is_some() {
        words::FONT_PICTURE_TITLE
    } else if pictured {
        drawn
    } else {
        words::SAMPLE_TITLE
    };
    let page = (!tab.picture && matches!(tab.open, Open::Nothing) && (pictured || in_console))
        .then(|| words::page_title(preview.article, title));
    let title = page.as_deref().unwrap_or(title);
    let lines = match (in_console, tab.picture) {
        (false, _) => Vec::new(),
        (true, false) => console::article_rows(preview.article),
        // the tab names no locale, so the detailed specimen shows no
        // locale's own lines
        (true, true) => vtium_config_core::specimen::detail_lines("")
            .into_iter()
            .map(|l| vec![canvas::span(l, vtium_config_widgets::color::Style::PLAIN)])
            .collect(),
    };
    draw::preview(buf, rect, title, lines, tab.color);
}

/// The line under the preview's box: the line beside the preview, cut
/// to the row with `…`, the rest of it behind F1; else `otherwise`.
///
/// References:
/// - ADR-1201 D4: the line beside the picture of the console.
fn caption(shared: &Shared, otherwise: Option<&str>, buf: &mut Buffer, panes: &Panes, color: bool) {
    let line = shared.pictures.line.as_ref().map(|m| m.line.as_str());
    let Some(text) = line.or(otherwise) else {
        return;
    };
    let r = panes.caption;
    let text = canvas::fit(text, usize::from(r.width));
    put(buf, r.x, r.y, &text, Role::Dim.style(color).cell(), r);
}

/// The full text of the line beside the preview, where it has more than
/// its row shows, for F1 after what is highlighted.
fn caption_text(tab: &Looks, shared: &Shared) -> Option<String> {
    let line = shared.pictures.line.as_ref()?;
    let width = usize::from(draw::Panes::of(tab.seen.get()).caption.width);
    match &line.more {
        Some(more) => Some(more.clone()),
        None => (canvas::cells(&line.line) > width).then(|| line.line.clone()),
    }
}

/// A pointer theme's box: the place the picture of its pointers goes,
/// which the shell draws there, or where this terminal shows no
/// pictures, a line for each of its pointers that names the shape and
/// where the console shows it.
fn pointers_box(
    shared: &Shared,
    theme: &std::path::Path,
    buf: &mut Buffer,
    rect: Rect,
    color: bool,
) {
    let size = preview::pointers::size(
        shared,
        preview::console_dpi(shared, shared.machine.dpi),
        theme,
    );
    let lines = if shared.console.graphics {
        Vec::new()
    } else {
        vtium_config_core::specimen::pointers::SHAPES
            .iter()
            .zip(words::POINTER_SHAPES)
            .map(|((_, shape), where_)| {
                let text = format!(" {shape:<8}{where_}");
                vec![canvas::span(
                    text,
                    vtium_config_widgets::color::Style::PLAIN,
                )]
            })
            .collect()
    };
    draw::preview(buf, rect, &words::pointers_title(size), lines, color);
}

/// A color scheme's box: its 16 colors, as many to a row as the box
/// holds, then the sample interface in the scheme's colors.
pub(crate) fn scheme_box(d: &Detail, buf: &mut Buffer, rect: Rect, color: bool) {
    draw::preview(buf, rect, &words::colors_title(&d.title), Vec::new(), color);
    let inside = Rect::new(
        rect.x.saturating_add(2),
        rect.y.saturating_add(1),
        rect.width.saturating_sub(3),
        rect.height.saturating_sub(2),
    );
    let swatches: Vec<(u8, vtium_term::Rgb)> = d
        .rows
        .iter()
        .filter_map(|r| match r {
            DetailRow::Swatches(s) => Some(s.clone()),
            _ => None,
        })
        .flatten()
        .collect();
    let per_row = (usize::from(inside.width) / SWATCH_CELLS).max(1);
    let mut y = inside.y;
    for chunk in swatches.chunks(per_row) {
        detail_row(
            &DetailRow::Swatches(chunk.to_vec()),
            buf,
            inside.x,
            y,
            inside,
            color,
        );
        y = y.saturating_add(1);
    }
    let samples = d.rows.iter().filter(|r| matches!(r, DetailRow::Sample(_)));
    if inside.bottom().saturating_sub(y) > 2 {
        y = y.saturating_add(1);
    }
    for (row, sample) in (y..inside.bottom()).zip(samples) {
        detail_row(sample, buf, inside.x, row, inside, color);
    }
}

/// The cells one swatch takes: its number, its block and its value.
const SWATCH_CELLS: usize = 14;

/// The lines of the highlighted look's card beside the list: those that
/// decide what the look draws.
const SIDE_LINES: [Line; 5] = [
    Line::FontSet,
    Line::Font,
    Line::Size,
    Line::Palette,
    Line::Vtlook,
];

/// The highlighted look's card beside the list: its name, the display
/// groups that use it, its font, size, color scheme and effects, and its
/// fonts where they are not all active.
fn side_card(shared: &Shared, look: &Look, used: &Used, buf: &mut Buffer, r: Rect, color: bool) {
    title(buf, r, &look.name, "", color);
    let users = format!(
        "{:<LABEL$}{}",
        words::USED_BY,
        users_line(shared, &look.name)
    );
    put(
        buf,
        r.x,
        r.y.saturating_add(1),
        &users,
        Role::Row.style(color).cell(),
        r,
    );
    let mut y = r.y.saturating_add(LINES_AT);
    for line in SIDE_LINES {
        let text = format!(
            "{:<LABEL$}{}",
            line.label(),
            card::shown(shared, look, line)
        );
        put(buf, r.x, y, &text, Role::Row.style(color).cell(), r);
        y = y.saturating_add(1);
    }
    // the look's fonts show beside the list only where they are not all
    // active, which the person needs to decide on
    let counts = missing::counts(used, &look.name);
    if !counts.all_active() {
        let parts = vec![
            (format!("{:<LABEL$}", words::LINE_FONTS), Role::Row),
            (format!("○ {}", missing::counted(&counts)), Role::Warning),
        ];
        put_parts(buf, r.x, y, &parts, color, r);
        put(
            buf,
            r.x.saturating_add(u16::try_from(LABEL).unwrap_or(0)),
            y.saturating_add(1),
            words::ENTER_FOR_WHICH,
            Role::Dim.style(color).cell(),
            r,
        );
    }
}

/// The facts of a font set, a color scheme or a pointer theme beside the
/// list: its title and the first of its detail's rows.
fn side_facts(d: &Detail, buf: &mut Buffer, r: Rect, color: bool) {
    title(buf, r, &d.title, "", color);
    let mut y = r.y.saturating_add(LINES_AT);
    let facts: Vec<DetailRow> = d
        .rows
        .iter()
        .take_while(|row| !matches!(row, DetailRow::Swatches(_) | DetailRow::Sample(_)))
        .cloned()
        .collect();
    let wrapped = wrapped_rows(&facts, usize::from(r.width));
    let mut rows: Vec<&DetailRow> = wrapped.iter().collect();
    // a heading whose rows the box below shows, and a blank row before
    // it, leave the facts
    while rows
        .last()
        .is_some_and(|row| is_heading(row) || row.words().is_empty())
    {
        rows.pop();
    }
    let room = usize::from(r.height.saturating_sub(LINES_AT));
    for row in rows.into_iter().take(room) {
        detail_row(row, buf, r.x, y, r, color);
        y = y.saturating_add(1);
    }
}

/// Whether `row` is a heading of a detail.
fn is_heading(row: &DetailRow) -> bool {
    matches!(row, DetailRow::Text(parts) if parts.len() == 1
        && parts.first().is_some_and(|(_, role)| *role == Role::Heading))
}

/// A title in its role, and `right`, such as a scheme's mark, after it
/// with a dot between, so the title reads as one line and never as a
/// label and its value.
///
/// References:
/// - The UI spec's every-screen.md, rule 14: a card's title is not a
///   field, and none sits where a label would.
pub(crate) fn title(buf: &mut Buffer, r: Rect, text: &str, right: &str, color: bool) {
    let x = put(buf, r.x, r.y, text, Role::Heading.style(color).cell(), r);
    if !right.is_empty() {
        put(
            buf,
            x,
            r.y,
            &format!(" · {right}"),
            Role::Dim.style(color).cell(),
            r,
        );
    }
}

/// The display groups that draw the look `name`, as the line Used by
/// names them.
fn users_line(shared: &Shared, name: &str) -> String {
    words::display_groups(&list::users(shared.document().text(), name))
}

/// One of a detail's rows at `x`, `y`.
pub(crate) fn detail_row(row: &DetailRow, buf: &mut Buffer, x: u16, y: u16, r: Rect, color: bool) {
    match row {
        DetailRow::Text(parts) => {
            put_parts(buf, x, y, parts, color, r);
        }
        DetailRow::Swatches(swatches) => {
            let mut at = x;
            for (n, rgb) in swatches {
                at = put(
                    buf,
                    at,
                    y,
                    &format!("{n:>2} "),
                    Role::Row.style(color).cell(),
                    r,
                );
                let block = if color {
                    ratatui_core::style::Style::default().fg(Cell::Rgb(rgb.r, rgb.g, rgb.b))
                } else {
                    Role::Row.style(false).cell()
                };
                at = put(buf, at, y, "██", block, r);
                at = put(
                    buf,
                    at,
                    y,
                    &format!(" {} ", resources::hex(*rgb)),
                    Role::Row.style(color).cell(),
                    r,
                );
            }
        }
        DetailRow::Sample(line) => {
            let mut at = x;
            for (text, style) in line {
                let style = if color {
                    *style
                } else {
                    ratatui_core::style::Style::default().add_modifier(style.add_modifier)
                };
                at = put(buf, at, y, text, style, r);
            }
        }
    }
}

/// A detail over the viewer: its title, then its rows from `top`.
fn detail_screen(d: &Detail, top: usize, buf: &mut Buffer, area: Rect, color: bool) {
    let r = inset(area);
    title(buf, r, &d.title, "", color);
    let mut y = r.y.saturating_add(LINES_AT);
    for row in detail_rows(d, area).iter().skip(top) {
        if y >= r.bottom() {
            break;
        }
        detail_row(row, buf, r.x.saturating_add(2), y, r, color);
        y = y.saturating_add(1);
    }
}

/// Where the detail `d`, scrolled to `top`, draws a row of a scheme's
/// colors in `area`: one rect for each such row in sight. Each row lists
/// colors side by side, and none is a field.
pub(crate) fn detail_swatches(d: &Detail, top: usize, area: Rect) -> Vec<Rect> {
    let r = inset(area);
    let x = r.x.saturating_add(2);
    let first = r.y.saturating_add(LINES_AT);
    (first..r.bottom())
        .zip(detail_rows(d, area).iter().skip(top))
        .filter(|(_, row)| matches!(row, DetailRow::Swatches(_)))
        .map(|(y, _)| Rect::new(x, y, r.right().saturating_sub(x), 1))
        .collect()
}

/// The rows a detail shows over `area`, each wrapped to its width
/// ([`wrapped_rows`]).
fn detail_rows(d: &Detail, area: Rect) -> Vec<DetailRow> {
    wrapped_rows(&d.rows, usize::from(inset(area).width.saturating_sub(2)))
}

/// `rows` in a column `width` cells wide. A row of one part that is wider
/// wraps onto the rows below it at its own indent, so a sentence such as
/// what a font set still misses shows whole. A row of several parts stays
/// one row, cut with `…`.
///
/// References:
/// - The UI spec's every-screen.md, rules 15 and 16: a text wraps inside
///   its column, and a message never ends in an ellipsis.
fn wrapped_rows(rows: &[DetailRow], width: usize) -> Vec<DetailRow> {
    let mut out = Vec::new();
    for row in rows {
        match row {
            DetailRow::Text(parts) => match parts.as_slice() {
                [(text, role)] if canvas::cells(text) > width => {
                    let body = text.trim_start_matches(' ');
                    let indent = text.len().saturating_sub(body.len());
                    let pad = " ".repeat(indent);
                    for line in draw::wrap(body, width.saturating_sub(indent), usize::MAX) {
                        out.push(DetailRow::Text(vec![(format!("{pad}{line}"), *role)]));
                    }
                }
                _ => out.push(row.clone()),
            },
            _ => out.push(row.clone()),
        }
    }
    out
}

/// The rows a detail can scroll to, so its last row stays in sight in
/// `area`.
pub fn detail_last_top(d: &Detail, area: Rect) -> usize {
    let room = usize::from(area.height.saturating_sub(LINES_AT));
    detail_rows(d, area).len().saturating_sub(room)
}

/// `area` less a column at each side.
pub(crate) fn inset(area: Rect) -> Rect {
    Rect::new(
        area.x.saturating_add(1),
        area.y,
        area.width.saturating_sub(2),
        area.height,
    )
}

/// The rows of the card `c` over `area`: each line's row, by its number,
/// and while More details is open, each of `roles` role rows after them.
fn card_rows(c: &Card, area: Rect, roles: usize) -> Vec<(Rect, usize)> {
    let r = inset(area);
    let lines = c.lines().len();
    let mut out = Vec::new();
    for i in 0..lines {
        let y =
            r.y.saturating_add(CARD_LINES_AT)
                .saturating_add(u16::try_from(i).unwrap_or(0));
        out.push((Rect::new(r.x, y, r.width, 1), i));
    }
    if !c.more {
        return out;
    }
    for j in 0..roles {
        let y =
            r.y.saturating_add(roles_at())
                .saturating_add(1)
                .saturating_add(u16::try_from(j).unwrap_or(u16::MAX));
        if y < r.bottom() {
            out.push((Rect::new(r.x, y, r.width, 1), lines.saturating_add(j)));
        }
    }
    out
}

/// The line that names the cell and the grid of the size the size list
/// highlights, wrapped into the rows beside the list box at `rect`, since
/// the list box covers the card's own line under its lines. Where the
/// font helper has not measured the size yet, nothing shows there.
///
/// References:
/// - ADR-1201 D4, "Sizes, live on a vtium console": the preview follows the highlight in a look card's size list.
fn sizes_beside(shared: &Shared, rect: Rect, buf: &mut Buffer, area: Rect, color: bool) {
    let Some(text) = shared.pictures.line.as_ref().map(|m| m.line.as_str()) else {
        return;
    };
    let r = inset(area);
    let x = rect.right().saturating_add(2);
    let width = usize::from(r.right().saturating_sub(x));
    if width < 12 {
        return;
    }
    let most = usize::from(rect.height.saturating_sub(2)).max(1);
    let style = Role::Dim.style(color).cell();
    for (i, row) in draw::wrap(text, width, most).iter().enumerate() {
        let y = rect
            .y
            .saturating_add(1)
            .saturating_add(u16::try_from(i).unwrap_or(u16::MAX));
        // the gap after the box's border is cleared too, so no letter of
        // the card under it shows between the box and the line
        let from = rect.right();
        let place = Rect::new(from, y, r.right().saturating_sub(from), 1);
        put(
            buf,
            from,
            y,
            &" ".repeat(usize::from(place.width)),
            style,
            place,
        );
        put(buf, x, y, row, style, place);
    }
}

/// The line about when a size applies, as this Save does it: at once at
/// the console, and at the next login on each VT away from it, where Save
/// installs with no trial.
///
/// References:
/// - The steering session's call on the hands-on walk of 2026-12-17, finding W6: every Save message says what this Save will do.
fn size_line(shared: &Shared) -> &'static str {
    if shared.installs.away {
        words::SIZE_NEXT_LOGIN
    } else {
        words::SIZE_APPLIES
    }
}

/// The cell of the card `c` over `area` where the line under its lines
/// starts: the line that names the cell and the grid of the look's size.
pub fn card_caption_at(c: &Card, area: Rect) -> (u16, u16) {
    let r = inset(area);
    (
        r.x,
        r.y.saturating_add(CARD_LINES_AT)
            .saturating_add(lines_rows(c.more)),
    )
}

/// The same box frames the text sample and bounds the picture. Leave
/// the size list free to draw across it.
fn sample_panes(c: &Card, area: Rect, graphics: bool) -> Option<Panes> {
    if c.more || graphics && matches!(c.open, CardOpen::List { .. }) {
        return None;
    }
    let r = inset(area);
    let top = card_caption_at(c, area).1.saturating_add(1);
    let rows = r.bottom().saturating_sub(top);
    (rows >= SAMPLE_MIN.saturating_add(2)).then(|| Panes {
        preview: Some(Rect::new(r.x, top, r.width, rows)),
        ..Panes::of(area)
    })
}

/// Where the sample goes. Even without a picture the card asks for the
/// cell and grid at the selected size.
///
/// References:
/// - ADR-1201 D4, "Sizes, live on a vtium console": the line under a look card's lines names the cell and the grid of its size.
pub fn card_place(c: &Card, area: Rect, graphics: bool) -> preview::Place {
    let panes = if matches!(c.open, CardOpen::Picker) {
        Some(crate::picker::panes(area))
    } else if graphics {
        sample_panes(c, area, graphics)
    } else {
        None
    };
    panes.and_then(|p| p.place()).unwrap_or_else(|| {
        let (x, y) = card_caption_at(c, area);
        preview::Place::new(x, y, 0, 0)
    })
}

/// The look's card over the viewer: its title, the display groups that
/// use the look with the key that gives it to this console, its lines,
/// and the line that names the cell and the grid of its size. While More
/// details is closed, the sample box under them; while it is open, the
/// look's fonts and its fonts by role. Returns where the cursor goes
/// while the name is typed.
fn card_screen(
    tab: &Looks,
    shared: &Shared,
    c: &Card,
    buf: &mut Buffer,
    area: Rect,
) -> Option<ratatui_core::layout::Position> {
    let color = tab.color;
    let r = inset(area);
    let text = shared.document().text();
    // where Undo took away the copy the card followed, the card shows the
    // built-in look again, as its next key settles
    let look = list::look(text, &c.name)
        .or_else(|| c.copied_from.as_deref().and_then(|b| list::look(text, b)));
    let Some(look) = look else {
        put(
            buf,
            r.x,
            r.y,
            &words::look_gone(&c.name),
            Role::Warning.style(color).cell(),
            r,
        );
        return None;
    };
    title(buf, r, &look.name, card::try_line(shared), color);
    let used = shared.fonts.used();
    let roles = missing::roles(used, &look.name);
    let rows = card_rows(c, area, roles.len());
    let lines = c.lines();
    let mut cursor = None;
    for (rect, i) in &rows {
        let lit = c.row == *i && !matches!(c.open, CardOpen::List { .. });
        let style = if lit { Role::RowHighlight } else { Role::Row }
            .style(color)
            .cell();
        put(
            buf,
            rect.x,
            rect.y,
            &" ".repeat(usize::from(rect.width)),
            style,
            *rect,
        );
        if let Some(line) = lines.get(*i) {
            if *line == Line::More {
                let mark = if c.more {
                    words::OPEN_MARK
                } else {
                    words::CLOSED_MARK
                };
                let text = format!("  {mark} {}", line.label());
                put(buf, rect.x, rect.y, &text, style, *rect);
                continue;
            }
            let typed = match (&c.open, line) {
                (CardOpen::Typing(typed), Line::Name) => Some(typed.text()),
                (CardOpen::Cell(text), Line::MinCell) => Some(text.as_str()),
                _ => None,
            };
            let value = match typed {
                Some(text) => {
                    let x = rect
                        .x
                        .saturating_add(u16::try_from(LABEL.saturating_add(2)).unwrap_or(0));
                    let cells = u16::try_from(canvas::cells(text)).unwrap_or(0);
                    cursor = Some(ratatui_core::layout::Position::new(
                        x.saturating_add(cells),
                        rect.y,
                    ));
                    text.to_owned()
                }
                None => card::shown(shared, &look, *line),
            };
            let text = format!("  {:<LABEL$}{value}", line.label());
            let at = put(buf, rect.x, rect.y, &text, style, *rect);
            if *line == Line::UsedBy
                && let Some(key) = card::used_by_key(shared, &look)
            {
                let dim = if lit {
                    style
                } else {
                    Role::Dim.style(color).cell()
                };
                put(buf, at.saturating_add(2), rect.y, key, dim, *rect);
            }
            if lit && line.key().is_some() {
                let at = rect.right().saturating_sub(5);
                put(buf, at, rect.y, words::STEPS, style, *rect);
            }
        } else if let Some(role) = roles.get(i.saturating_sub(lines.len())) {
            role_row(role, lit, buf, *rect, color);
        }
    }
    // the cell and the grid the look's size gives, or at the size the
    // size list highlights, once the font helper has measured it
    let (_, caption_y) = card_caption_at(c, area);
    let sizes = shared.pictures.line.as_ref().map(|m| m.line.as_str());
    put(
        buf,
        r.x,
        caption_y,
        &canvas::fit(sizes.unwrap_or(size_line(shared)), usize::from(r.width)),
        Role::Dim.style(color).cell(),
        r,
    );
    if !c.more {
        if (shared.console.graphics || preview::text_preview(&shared.console))
            && let Some(panes) = sample_panes(c, area, shared.console.graphics)
        {
            look_preview(tab, shared, buf, &panes, words::LOOK_PICTURE_TITLE);
        }
        return cursor;
    }
    let heading_y = r.y.saturating_add(roles_at());
    put(
        buf,
        r.x,
        heading_y,
        words::FONTS_BY_ROLE,
        Role::Heading.style(color).cell(),
        r,
    );
    // whether the look's fonts are active, as a line of its own above
    // the heading, as the card beside the list says it
    let counts = missing::counts(used, &look.name);
    let right = if counts.not_active > 0 {
        words::activate_line(counts.not_active)
    } else if counts.all_active() {
        words::ALL_ACTIVE.to_owned()
    } else {
        vtium_config_core::fontuse::NOT_ALL_ACTIVE.0.to_owned()
    };
    let role = if counts.all_active() {
        Role::Active
    } else {
        Role::Warning
    };
    let label = format!("  {:<LABEL$}", words::LINE_FONTS);
    let at = put(
        buf,
        r.x,
        heading_y.saturating_sub(1),
        &label,
        Role::Row.style(color).cell(),
        r,
    );
    put(
        buf,
        at,
        heading_y.saturating_sub(1),
        &right,
        role.style(color).cell(),
        r,
    );
    if roles.is_empty() {
        let text = match card::font_set(shared, &look) {
            Some(f) if vtium_font_helper::frit::RESERVED.contains(&f.as_str()) => {
                words::built_in_text(&f)
            }
            _ => words::NO_FONT_FILES.to_owned(),
        };
        put(
            buf,
            r.x.saturating_add(2),
            heading_y.saturating_add(1),
            &text,
            Role::Dim.style(color).cell(),
            r,
        );
    }
    cursor
}

/// The cells a role row keeps after its font for the mark and the hint,
/// as in "○ not active  [A] activates the font", the widest of them, so
/// the hint ends with its last word (every-screen.md rule 16) and the font,
/// a name, is what shortens.
const ROLE_TAIL: usize = 38;

/// One row of "Fonts by role": the role, the font, its mark, and what a
/// key does about it.
fn role_row(role: &RoleRow, lit: bool, buf: &mut Buffer, rect: Rect, color: bool) {
    let base = if lit { Role::RowHighlight } else { Role::Row };
    let font_w = usize::from(rect.width)
        .saturating_sub(LABEL + 2 + ROLE_TAIL)
        .clamp(10, 47);
    let font = canvas::fit(&role.font, font_w.saturating_sub(1));
    let mut parts = vec![(format!("  {:<LABEL$}{font:<font_w$}", role.role), base)];
    if let Some(state) = &role.state {
        if lit {
            parts.push((state.words(), base));
        } else {
            parts.extend(missing::state_mark(state));
        }
        let hint = match state {
            State::Missing | State::FailsTrust { .. } => Some(words::SAYS_WHY),
            State::NotActive => Some(words::ACTIVATES_IT),
            _ => None,
        };
        if let Some(hint) = hint {
            parts.push((format!("  {hint}"), if lit { base } else { Role::Dim }));
        }
    }
    put_parts(buf, rect.x, rect.y, &parts, color, rect);
}

/// Where the list box of `line` goes, under the line's row.
pub fn list_box_rect(
    c: &Card,
    list: &vtium_config_widgets::list_box::ListBox,
    choices: &card::LineChoices,
    area: Rect,
) -> Rect {
    let rows = card_rows(c, area, 0);
    let row = c
        .lines()
        .iter()
        .position(|l| *l == choices.line)
        .unwrap_or(c.row);
    let y = rows
        .iter()
        .find(|(_, i)| *i == row)
        .map_or(area.y, |(r, _)| r.y);
    // the box's border sits one column before the line's value
    let x = inset(area)
        .x
        .saturating_add(u16::try_from(LABEL.saturating_add(1)).unwrap_or(0));
    list.place(choices, area, y, x)
}

/// What the look `c` still misses, over the viewer, from line `top`.
fn misses_screen(tab: &Looks, shared: &Shared, c: &Card, top: usize, buf: &mut Buffer, area: Rect) {
    let color = tab.color;
    let r = inset(area);
    put(
        buf,
        r.x,
        r.y,
        &words::misses_title(&c.name),
        Role::Heading.style(color).cell(),
        r,
    );
    let lines = misses_lines(shared, &c.name, usize::from(r.width).saturating_sub(4));
    let mut y = r.y.saturating_add(LINES_AT);
    for line in lines.iter().skip(top) {
        if y >= r.bottom() {
            break;
        }
        put(
            buf,
            r.x.saturating_add(2),
            y,
            line,
            Role::Row.style(color).cell(),
            r,
        );
        y = y.saturating_add(1);
    }
}

/// The lines of what the look `name` misses, wrapped to `width`, and the
/// line that says what `[A]` does where a font can be activated.
pub fn misses_lines(shared: &Shared, name: &str, width: usize) -> Vec<String> {
    let used = shared.fonts.used();
    let mut out = Vec::new();
    for line in missing::misses(used, name) {
        out.extend(draw::wrap(&line, width, 6));
    }
    let n = missing::counts(used, name).not_active;
    if n > 0 {
        out.push(String::new());
        out.push(words::activate_hint(n));
    }
    out
}

/// Where each part of the tab is drawn in `area`.
pub fn places(tab: &Looks, shared: &Shared, area: Rect) -> Places {
    match &tab.open {
        Open::Nothing => {
            let (_, rows, offset) = list_rows(tab, shared, area);
            let list = Panes::of(area).list;
            let items = (0..list.height)
                .zip(rows.iter().skip(offset))
                .filter_map(|(dy, row)| match row {
                    Row::Item(i) => Some((
                        Rect::new(list.x, list.y.saturating_add(dy), list.width, 1),
                        *i,
                    )),
                    Row::Heading(_) | Row::Detail(_) => None,
                })
                .collect();
            Places {
                items,
                ..Places::default()
            }
        }
        Open::Card(c) => {
            let used = shared.fonts.used();
            let roles = missing::roles(used, &c.name).len();
            let list = match &c.open {
                CardOpen::List { list, line } => {
                    list::look(shared.document().text(), &c.name).map(|look| {
                        let choices = card::choices(shared, &look, *line);
                        let rect = list_box_rect(c, list, &choices, area);
                        list.places(&choices, rect)
                    })
                }
                _ => None,
            };
            Places {
                card: match c.open {
                    CardOpen::Missing { .. } | CardOpen::Picker => Vec::new(),
                    _ => card_rows(c, area, roles),
                },
                list,
                ..Places::default()
            }
        }
        Open::Detail { .. } => Places::default(),
    }
}

/// F1's text for what is highlighted, or nothing while a name is typed.
pub fn full_text(tab: &Looks, shared: &Shared) -> Option<String> {
    let used = shared.fonts.used();
    match &tab.open {
        Open::Nothing => {
            let text = match tab.highlighted(shared)? {
                Item::Look(name) => Some(look_text(shared, &name, used)),
                item => resources::detail(shared, &item, used).map(|d| d.text()),
            };
            match (text, caption_text(tab, shared)) {
                (Some(text), Some(caption)) => Some(format!("{}\n\n{caption}", text.trim_end())),
                (text, None) => text,
                (None, caption) => caption,
            }
        }
        Open::Card(c) => match &c.open {
            CardOpen::Typing(_) | CardOpen::Cell(_) | CardOpen::Picker => None,
            CardOpen::Missing { .. } => Some(misses_lines(shared, &c.name, usize::MAX).join("\n")),
            CardOpen::List { .. } | CardOpen::Nothing => {
                let look = list::look(shared.document().text(), &c.name)?;
                match c.line() {
                    Some(line) => Some(line_text(shared, &look, line)),
                    None => {
                        let roles = missing::roles(used, &c.name);
                        let role = roles.get(c.row.saturating_sub(c.lines().len()))?;
                        Some(role_text(role))
                    }
                }
            }
        },
        Open::Detail { item, .. } => resources::detail(shared, item, used).map(|d| d.text()),
    }
}

/// A look's card in full, as F1 shows it beside the list.
fn look_text(shared: &Shared, name: &str, used: &Used) -> String {
    let Some(look) = list::look(shared.document().text(), name) else {
        return String::new();
    };
    let mut out = format!("{name} · {}\n\n", users_line(shared, name));
    for line in Line::ALL.iter().skip(1).filter(|l| **l != Line::More) {
        out.push_str(&format!(
            "{:<LABEL$}{}\n",
            line.label(),
            card::shown(shared, &look, *line)
        ));
    }
    let partial = list::partial(shared, &look);
    if !partial.is_empty() {
        out.push('\n');
        out.push_str(&words::partial_stack(&partial));
        out.push('\n');
    }
    out.push('\n');
    out.push_str(words::FONTS_BY_ROLE);
    out.push('\n');
    for role in missing::roles(used, name) {
        out.push_str(&role_text(&role));
        out.push('\n');
    }
    for line in missing::misses(used, name) {
        out.push_str(&line);
        out.push('\n');
    }
    out
}

/// A card line in full: its value, the key's help text for the smallest
/// cell, and its choices.
fn line_text(shared: &Shared, look: &Look, line: Line) -> String {
    let mut out = format!("{}: {}", line.label(), card::shown(shared, look, line));
    if line == Line::MinCell {
        for paragraph in vtium_settings::keys::MIN_CELL.paragraphs() {
            out.push_str("\n\n");
            out.push_str(paragraph);
        }
    }
    let c = card::choices(shared, look, line);
    if !c.choices.is_empty() {
        out.push_str("\n\n");
        out.push_str(words::ITS_CHOICES);
        for choice in &c.choices {
            out.push_str("\n  ");
            out.push_str(&choice.text);
        }
    }
    out
}

/// A role's fonts in full: each file and its state, with why it is not
/// active.
fn role_text(role: &RoleRow) -> String {
    let mut out = format!("{}: {}", role.role, role.font);
    for font in &role.files {
        out.push_str(&format!("\n  {}  {}", font.name(), font.state.words()));
        if let Some(why) = font.state.reason() {
            out.push_str(&format!("\n    {why}"));
        }
    }
    out
}

/// Find's item for `item`, at its place `index` in the list.
pub fn find_item(shared: &Shared, item: &Item, index: usize, used: &Used) -> FindItem {
    let name = item.name(shared);
    let (kind, fact) = match item {
        Item::Look(n) => {
            let look = list::look(shared.document().text(), n).unwrap_or_default();
            let fact = format!(
                "{} · {}",
                card::shown(shared, &look, Line::Font),
                card::shown(shared, &look, Line::Size)
            );
            let fact = match missing::mark(used, n) {
                Some(m) => format!("{fact} · {m}"),
                None => fact,
            };
            (words::KIND_LOOK, fact)
        }
        Item::Section => (words::KIND_SECTION, String::new()),
        Item::FontSet(n) => (words::KIND_FONT_SET, {
            let (top, looks) = crate::resources::set_users(shared, n);
            words::used_by(top, &looks)
        }),
        Item::Scheme(_) | Item::Pointer(_) => (
            if matches!(item, Item::Scheme(_)) {
                words::KIND_SCHEME
            } else {
                words::KIND_POINTER
            },
            resources::detail(shared, item, used)
                .and_then(|d| {
                    d.rows
                        .iter()
                        .find(|r| r.words().starts_with(words::STATE))
                        .map(DetailRow::words)
                })
                .unwrap_or_default(),
        ),
    };
    FindItem {
        name,
        description: Some(kind.to_owned()),
        place: words::LOOKS.to_owned(),
        fact: canvas::fit(fact.trim(), 60),
        index,
    }
}
