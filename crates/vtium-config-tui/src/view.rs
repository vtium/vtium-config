//! The view: the frame of every screen around the open tab, the search row
//! where one is open, the sheets open over the tab, the message on the
//! viewer's last row, which holds Use's question while its countdown runs,
//! and an open menu over everything. [`layout`] is the
//! one pure function that places it all, which [`draw`] draws from and
//! which update reads where a click lands, so a click lands on what it
//! hits.
//!
//! The search row shows the navigation state's `?` search over the tab's
//! list, or else the search of the list box open in the tab, which the tab
//! answers through `Tab::search`. The action bar shows the open tab's
//! buttons with the labels the tab gives them, such as a count.
//!
//! The cells under a picture of the console that shows are marked to
//! skip, so no frame writes over the picture. [`screen_at`] draws the
//! screen at another size, for the picture of vtium-config's own screen
//! in another font.
//!
//! Each of the view's entries, [`layout`], [`draw`] and [`screen_at`],
//! measures text by the console's `cluster-width` rule that the shared
//! state read at start, so the rows the view lays out count the cells the
//! console gives each character.
//!
//! References:
//! - ADR-1206 D5, "ratatui draws what changed": the cells under a kitty
//!   graphics picture are marked to skip.
//! - ADR-1206 D4, "Drawing takes the size as an argument": the view draws
//!   the picture of the console at the picture's size, and nothing
//!   overwrites the model's size to draw.
//! - ADR-1206 D4, "One frame for every screen": one layout function
//!   computes the frame, hands the viewer to the open tab, and returns
//!   the places a click hits.
//! - ADR-1206 D2: the view takes the model read-only.
//! - ADR-1403 D11, "The frame", "The action bar": the top row, the
//!   viewer, the message's row and the bar, whose Undo and Redo show only
//!   while there is a step.

use ratatui_core::backend::TestBackend;
use ratatui_core::buffer::{Buffer, CellDiffOption};
use ratatui_core::layout::{Position, Rect};
use ratatui_core::terminal::{Frame, Terminal};
use vtium_config_core::ui::Action;
use vtium_config_widgets::canvas::{Row, span};
use vtium_config_widgets::color::Style;
use vtium_config_widgets::contract;
use vtium_config_widgets::frame::{
    Bar, Count, Facts, FrameLayout, Message, Options, TabName, TopRow,
};
use vtium_config_widgets::menu::{self, MenuLayout, Open as Drawn, Opens, Pull};
use vtium_config_widgets::roles::Role;
use vtium_config_widgets::search;

use crate::app::{self, App, MIN_SIZE, Size};
use crate::menus::{self, Choice, Line, Then};
use crate::nav::menus::Which;
use crate::words;

/// The screen as the view draws it and update reads it.
pub struct Layout {
    /// The node the person is on.
    pub node: &'static str,
    /// The action bar's buttons.
    pub bar: Bar,
    /// The frame's regions and the places a click hits.
    pub frame: FrameLayout,
    /// The lines of More's menu: the buttons the bar has no room for.
    pub more: Vec<Line>,
    /// The open menu: its lines, its submenu's lines, and where it is
    /// drawn.
    pub menu: Option<MenuShown>,
}

/// An open menu as it is drawn.
pub struct MenuShown {
    pub lines: Vec<Line>,
    pub sub: Vec<Line>,
    pub layout: MenuLayout,
}

/// The layout of the screen for `app`.
pub fn layout(app: &App) -> Layout {
    let _rule = app.shared().measure();
    layout_at(app, app.size())
}

/// The layout of the screen for `app` on a screen of `size`.
fn layout_at(app: &App, size: Size) -> Layout {
    let area = Rect::new(0, 0, size.cols, size.rows);
    let nav = app.nav();
    let shared = app.shared();
    let node = if size == app.size() {
        app.node()
    } else {
        node_at(app, size)
    };
    let tab_node = nav.tab_node(app.tabs());
    // More's menu opens over the bar of the screen under it, and lists
    // what that bar has no room for
    let bar_node = match nav.menu() {
        Some(m) if m.which == Which::More => nav.under_menu(app.tabs(), size.too_small()),
        _ => node,
    };
    let bar = bar_of(app, bar_node, tab_node);
    let names: Vec<TabName<'_>> = app
        .tabs()
        .iter()
        .map(|t| TabName {
            name: t.name(),
            letter: t.letter(),
        })
        .collect();
    let open_menu = nav.menu().and_then(|m| match m.which {
        Which::File => Some(vtium_config_widgets::frame::MenuName::File),
        Which::Actions => Some(vtium_config_widgets::frame::MenuName::Actions),
        Which::More => None,
    });
    let document = shared.document();
    let top = TopRow {
        tabs: &names,
        open_tab: nav.tab(),
        open_menu,
        facts: Facts {
            name: document.name(),
            mode: app.macro_mode(),
            not_saved: Count::opening(document.count()),
            problems: Count::opening(crate::sheets::problems::gather(shared).len()),
        },
    };
    // Find takes the rows of its matches and its row; the search row one
    let find_rows = nav.sheets().last().map_or(0, |s| s.search_rows());
    let options = Options {
        search_rows: find_rows.max(u16::from(search_shown(app).is_some())),
        message: shared.message.is_some() || nav.question().is_some() || app.live().using.is_some(),
    };
    let bar = sheet_with_save(app, bar_node, bar, |b| {
        FrameLayout::new(area, options, &top, b)
            .places()
            .hidden
            .is_empty()
    });
    let frame = FrameLayout::new(area, options, &top, &bar);
    let places = frame.places();
    let more: Vec<Line> = places
        .hidden
        .iter()
        .filter_map(|&i| bar.buttons.get(i))
        .zip(bar.more_menu(&places.hidden))
        .filter_map(|(button, entry)| match entry {
            menu::Entry::Item(item) => Some(Line::Choice(Choice {
                item,
                then: Then::Act(Action::of(button.action?)),
            })),
            menu::Entry::Separator => None,
        })
        .collect();
    let menu = nav.menu().map(|open| {
        let tab = app.tabs().get(nav.tab());
        let lines = app::menu_lines(shared, tab, open.which, &more);
        let cx = menus::Context { shared };
        let sub = open
            .sub
            .map(|s| menus::submenu(s.which, &cx))
            .unwrap_or_default();
        let menu_area = places.menu_area();
        let (at, opens) = match open.which {
            Which::File => (Position::new(places.menus[0].x, menu_area.y), Opens::Down),
            Which::Actions => (Position::new(places.menus[1].x, menu_area.y), Opens::Down),
            Which::More => (
                Position::new(places.more.map_or(0, |m| m.x), places.regions.bottom_rule.y),
                Opens::Up,
            ),
        };
        let entries = menus::entries(&lines);
        let sub_entries = menus::entries(&sub);
        let offset = shown_from(menu_area, at, opens, entries.len(), open.highlight);
        let pull = Pull {
            entries: &entries,
            highlight: open.highlight,
            offset,
        };
        let sub_pull = open.sub.map(|s| {
            (
                s.item,
                Pull {
                    entries: &sub_entries,
                    highlight: s.highlight,
                    offset: 0,
                },
            )
        });
        let layout = menu::layout(
            menu_area,
            &Drawn {
                at,
                opens,
                menu: pull,
                sub: sub_pull,
            },
        );
        MenuShown { lines, sub, layout }
    });
    Layout {
        node,
        bar,
        frame,
        more,
        menu,
    }
}

/// The node the person is on, on a screen of `size`: Use's countdown
/// while one runs, as [`App::node`] says at the App's own size.
fn node_at(app: &App, size: Size) -> &'static str {
    if app.live().using.is_some() {
        return crate::app::USING;
    }
    app.nav().node(app.tabs(), size.too_small())
}

/// Draws the screen for `app` into `frame`, with the cells under the
/// picture that shows marked to skip.
pub fn draw(app: &App, frame: &mut Frame<'_>) {
    let _rule = app.shared().measure();
    draw_at(app, app.size(), frame);
    skip_picture(app, frame.buffer_mut());
}

/// Marks the cells under the picture of the console that shows, and under
/// each script card's picture beside it, to skip, so the frame writes
/// nothing over a picture: a terminal that draws a picture on the text's
/// cells loses the part of it that text is written over.
fn skip_picture(app: &App, buf: &mut Buffer) {
    let pictures = &app.shared().pictures;
    let Some(covered) = pictures.shown else {
        return;
    };
    let clip = |n: usize| u16::try_from(n).unwrap_or(u16::MAX);
    for covered in std::iter::once(&covered).chain(&pictures.cards_shown) {
        let rect = Rect::new(
            clip(covered.col),
            clip(covered.row),
            clip(covered.cols),
            clip(covered.rows),
        )
        .intersection(buf.area);
        for position in rect.positions() {
            buf[position].set_diff_option(CellDiffOption::Skip);
        }
    }
}

/// The screen as `app` would draw it on a screen of `size`, read back as
/// rows of styled text, with no picture on it: what the picture of
/// vtium-config's own screen in another font shows. The App keeps its own
/// size. Each tab keeps the viewer it was last drawn in, which its
/// preview's place is read from, so the screen is then drawn again at
/// the App's own size, and that frame is thrown away.
pub fn screen_at(app: &App, size: Size) -> Vec<Row> {
    let _rule = app.shared().measure();
    let drawn = |size: Size, keep: &mut dyn FnMut(&Buffer)| {
        // a backend in memory cannot fail
        let Ok(mut terminal) = Terminal::new(TestBackend::new(size.cols, size.rows));
        let Ok(frame) = terminal.draw(|frame| draw_at(app, size, frame));
        keep(frame.buffer);
    };
    let mut screen = Vec::new();
    drawn(size, &mut |buf| screen = rows(buf));
    drawn(app.size(), &mut |_| {});
    screen
}

/// The rows of `buf`, each run of cells in one style a span. A cell that a
/// wide character covers, by the console's width rule, is the character's
/// and adds nothing to the row.
fn rows(buf: &Buffer) -> Vec<Row> {
    let area = buf.area;
    (area.top()..area.bottom())
        .map(|y| {
            let mut row: Row = Vec::new();
            let mut x = area.left();
            while x < area.right() {
                let cell = &buf[(x, y)];
                let style = Style::of_cell(cell.style());
                match row.last_mut() {
                    Some(s) if s.style == style => s.text.push_str(cell.symbol()),
                    _ => row.push(span(cell.symbol(), style)),
                }
                x = x.saturating_add(
                    vtium_config_widgets::backend::console_width(cell.symbol()).max(1),
                );
            }
            row
        })
        .collect()
}

/// The sheet open over the viewer, such as the question before a system
/// font is installed, if one is, with the part of the viewer it leaves
/// the open tab and the area it takes.
fn live_sheet(app: &App, viewer: Rect) -> Option<(crate::live::sheet::Open, Rect, Rect)> {
    let tab = app.tabs().get(app.nav().tab());
    crate::live::sheet::open(app, viewer).map(|open| {
        let taken = tab.and_then(|t| t.rows_taken(app.shared(), viewer));
        let (viewer, area) = open.place(viewer, taken);
        (open, viewer, area)
    })
}

/// The area the open tab draws in at `app`'s size: the viewer, or the
/// part of it that a sheet open over the viewer leaves. `None` where the
/// screen is too small to draw the tab.
pub fn tab_area(app: &App) -> Option<Rect> {
    if app.size().too_small() {
        return None;
    }
    let viewer = layout(app).frame.regions().viewer;
    Some(live_sheet(app, viewer).map_or(viewer, |s| s.1))
}

/// Draws the screen for `app` on a screen of `size` into `frame`.
fn draw_at(app: &App, size: Size, frame: &mut Frame<'_>) {
    if size.too_small() {
        too_small(app, size, frame);
        return;
    }
    let shown = layout_at(app, size);
    let regions = *shown.frame.regions();
    let nav = app.nav();
    let tab = app.tabs().get(nav.tab());
    let sheet = live_sheet(app, regions.viewer);
    if let Some(tab) = tab {
        let viewer = sheet.as_ref().map_or(regions.viewer, |s| s.1);
        tab.draw(app.shared(), frame, viewer);
    }
    let message = message(app);
    let color = app.color();
    let buf = frame.buffer_mut();
    shown.frame.draw(buf, message.as_ref(), color);
    if let Some((open, _, area)) = &sheet {
        open.draw(buf, *area, color);
    }
    let find = nav.sheets().last().is_some_and(|s| s.search().is_some());
    if let (Some(search), Some(area), false) = (search_shown(app), regions.search, find) {
        search::row::draw(search, buf, area, color);
    }
    let mut cursor = None;
    for sheet in nav.sheets() {
        cursor = sheet.draw(buf, &sheet.place(&regions), color).or(cursor);
    }
    if nav
        .question()
        .is_some_and(|q| q.node == crate::app::keep::QUIT_QUESTION)
    {
        quit_changes(app, buf, regions.viewer, color);
    }
    if let Some(menu) = &shown.menu {
        menu.layout.draw(buf, color);
    }
    // the console's cursor on the `_` of a name being typed in a sheet
    if let Some(at) = cursor {
        frame.set_cursor_position(at);
    }
}

/// The changes not saved that the question before quitting names, each on
/// its own line, in a box across the foot of the viewer, above the
/// question on the message row. A name wider than the box wraps inside
/// it. Where the viewer has no room for every line, the last row counts
/// the changes it leaves out, which Save's review lists.
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 7: the
///   question names each change on its own line.
/// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rules 15
///   and 17: a line wraps inside its column, and a box covers each row
///   it sits on from edge to edge.
fn quit_changes(app: &App, buf: &mut Buffer, viewer: Rect, color: bool) {
    let shared = app.shared();
    let mut names = shared.documents.history().unsaved();
    if names.is_empty() {
        names = shared.document().changes_named();
    }
    let room = usize::from(viewer.width.saturating_sub(4)).max(1);
    let wrapped: Vec<Vec<String>> = names
        .iter()
        .map(|n| vtium_config_widgets::canvas::wrap(n, room, usize::MAX))
        .collect();
    let rows = usize::from(viewer.height.saturating_sub(2));
    let mut lines: Vec<String> = Vec::new();
    for (i, name) in wrapped.iter().enumerate() {
        let left = names.len().saturating_sub(i);
        // the last row counts what does not fit, where any is left
        let spare = if left > 1 { 1 } else { 0 };
        if lines.len().saturating_add(name.len()).saturating_add(spare) > rows {
            lines.push(words::more_changes(left));
            break;
        }
        lines.extend(name.iter().cloned());
    }
    let height = u16::try_from(lines.len().saturating_add(2))
        .unwrap_or(u16::MAX)
        .min(viewer.height);
    let area = Rect::new(
        viewer.x,
        viewer.bottom().saturating_sub(height),
        viewer.width,
        height,
    );
    let frame = menu::sheet::layout(area, words::QUIT_CHANGES, false);
    frame.draw(buf, color);
    let inner = frame.inner();
    for (y, line) in (0..inner.height).zip(&lines) {
        crate::sheets::put(buf, inner, 0, y, line, Role::Row, color);
    }
}

/// The search the search row shows: the navigation state's search over
/// the tab's list while it acts, else the search of the list box open in
/// the tab.
pub(crate) fn search_shown(app: &App) -> Option<&search::Search> {
    let nav = app.nav();
    nav.live_search(app.tabs())
        .or_else(|| app.tabs().get(nav.tab()).and_then(|t| t.search()))
}

/// The message on the viewer's last row: Use's question while its
/// countdown runs, or the line that says vtium-config asks the console
/// before it does; the question while one is open; or the message line's.
fn message(app: &App) -> Option<Message> {
    if let Some(u) = &app.live().using {
        let text = if u.answered {
            crate::live::words::keep_question(u.left)
        } else {
            crate::live::words::asking(&u.what)
        };
        return Some(Message {
            text,
            role: Role::Heading,
        });
    }
    if let Some(q) = app.nav().question() {
        return Some(Message {
            text: q.text.clone(),
            role: Role::Heading,
        });
    }
    app.shared().message.as_ref().map(|m| Message {
        text: m.line.clone(),
        role: Role::Row,
    })
}

/// The screen below the minimum size: the line that says how large the
/// screen must be, then `[u]` where it can put the console's font back,
/// or else what the last key did there, or the question before quitting,
/// each broken between words to the screen's width. While Use counts
/// down, its question takes the screen instead.
fn too_small(app: &App, size: Size, frame: &mut Frame<'_>) {
    let area = frame.area();
    let width = usize::from(area.width);
    // while Use counts down, its question takes the screen: the look the
    // console draws left it this small, and the question says so beside
    // the countdown, broken between words to the screen's width
    if let Some(u) = &app.live().using {
        let text = if u.answered {
            crate::live::words::keep_small_question(
                u.left, size.cols, size.rows, MIN_SIZE.0, MIN_SIZE.1,
            )
        } else {
            crate::live::words::asking(&u.what)
        };
        let style = Role::Heading.style(app.color()).cell();
        let rows = joined(text.split(' ').map(str::to_owned), " ", width);
        for (y, row) in (0..area.height).zip(rows) {
            frame.buffer_mut().set_stringn(0, y, &row, width, style);
        }
        return;
    }
    // the line that says how large the screen must be, broken between
    // words to the screen's width, so `[q] Quit` at its end shows on a
    // screen narrower than the line
    let broken = |text: &str| joined(text.split(' ').map(str::to_owned), " ", width);
    let row_style = Role::Row.style(app.color()).cell();
    let line = words::too_small(MIN_SIZE.0, MIN_SIZE.1, size.cols, size.rows);
    let mut rows: Vec<_> = broken(&line).into_iter().map(|r| (r, row_style)).collect();
    if let Some(q) = app.nav().question() {
        // the question before quitting asks on the rows below, broken
        // between words, and the keys that answer it follow, since this
        // screen has no action bar to name them
        let style = Role::Heading.style(app.color()).cell();
        let keys = buttons_of(app, app.node(), "")
            .buttons
            .into_iter()
            .map(|b| format!("[{key}] {label}", key = b.key, label = b.label));
        rows.extend(
            broken(&q.text)
                .into_iter()
                .chain(joined(keys, "  ", width))
                .map(|r| (r, style)),
        );
    } else if crate::live::leave::changed(app.shared(), app.live()) {
        // where vtium-config changed the console's font, `u` puts it back,
        // and the row below says so
        rows.push((words::PUT_FONT_BACK.to_owned(), row_style));
    } else if let Some(m) = &app.shared().message {
        // otherwise the rows below say what the last key did, such as `u`
        // with nothing to put back, broken between words
        rows.extend(broken(&m.line).into_iter().map(|r| (r, row_style)));
    }
    for (y, (row, style)) in (0..area.height).zip(rows) {
        frame.buffer_mut().set_stringn(0, y, &row, width, style);
    }
}

/// `parts` laid out in rows of at most `width` characters, with `gap`
/// between two parts of a row; a part wider than `width` takes a row of
/// its own.
fn joined(parts: impl Iterator<Item = String>, gap: &str, width: usize) -> Vec<String> {
    let mut rows: Vec<String> = Vec::new();
    for part in parts {
        match rows.last_mut() {
            Some(row)
                if row.chars().count() + gap.chars().count() + part.chars().count() <= width =>
            {
                row.push_str(gap);
                row.push_str(&part);
            }
            _ => rows.push(part),
        }
    }
    rows
}

/// The action bar on `node`: the open tab's own bar, with the labels the
/// tab gives its buttons, while nothing of the shell is open over it,
/// otherwise the node's buttons, with Undo only while there is a step to
/// undo, Redo only while there is one to redo, and `[f] Fix` only while
/// the open tab's screen shows a problem.
///
/// References:
/// - ADR-1403 D11, "Problems and their fixes": a screen offers `[f] Fix`
///   while it shows a problem.
fn bar_of(app: &App, node: &'static str, tab_node: &'static str) -> Bar {
    buttons_of(app, node, tab_node)
}

/// The buttons of the action bar on `node`, as the sheet on top, the open
/// tab or the tables give them. Undo shows only while there is a step to
/// undo, and Redo only while there is one to redo, on a sheet's bar too.
fn buttons_of(app: &App, node: &'static str, tab_node: &'static str) -> Bar {
    let shared = app.shared();
    let history = shared.documents.history();
    let (undo, redo) = (history.to_undo().is_some(), history.to_redo().is_some());
    let stepless =
        |id: &str| id.starts_with("ctrl-z.") && !undo || id.starts_with("ctrl-y.") && !redo;
    // a sheet on top names its own buttons
    if let Some(sheet) = app.nav().sheets().last().filter(|s| s.node() == node) {
        let mut bar = sheet.bar();
        bar.buttons.retain(|b| !b.action.is_some_and(stepless));
        return bar;
    }
    let tab = app.tabs().get(app.nav().tab()).filter(|_| node == tab_node);
    let rows = match tab {
        Some(tab) => tab.bar(shared),
        None => contract::buttons(node),
    };
    // `[f] Fix` shows only while the tab's screen shows a problem
    let fix = tab.is_some() && app.fix_here().is_some();
    let mut bar = Bar::from_rows(rows.into_iter().filter(|r| {
        let id = r.id;
        !(stepless(id) || vtium_config_widgets::tab::FIX_ROWS.contains(&id) && !fix)
    }));
    for (row, label) in tab.map(|t| t.bar_labels(shared)).unwrap_or_default() {
        if let Some(button) = bar.buttons.iter_mut().find(|b| b.action == Some(row)) {
            button.label = label;
        }
    }
    // the More menu names in full a button the bar shortens
    for (row, name) in tab.map(|t| t.more_labels(shared)).unwrap_or_default() {
        if let Some(button) = bar.buttons.iter_mut().find(|b| b.action == Some(row)) {
            button.more = Some(name);
        }
    }
    with_save(quit_labels(bar, node), node)
}

/// `bar` with the quit question's own labels where `node` is that
/// question: `[s] Save now`, `[q] Quit and discard` and `[Esc] Go back`,
/// which say what each answer does with the changes not saved.
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 7: the
///   question offers Save now, Quit and discard, and Go back.
fn quit_labels(mut bar: Bar, node: &str) -> Bar {
    if node != crate::app::keep::QUIT_QUESTION {
        return bar;
    }
    for button in &mut bar.buttons {
        let label = match button.action {
            Some(crate::app::keep::SAVE_THEN_QUIT) => app::words::SAVE_NOW,
            Some(crate::app::keep::DISCARD) => app::words::QUIT_AND_DISCARD,
            Some("esc.question") => app::words::GO_BACK,
            _ => continue,
        };
        label.clone_into(&mut button.label);
    }
    bar
}

/// `bar`, the bar of the tab's node `node` with no sheet over it, with
/// `[Ctrl+S] Save` where Ctrl+S opens Save's review there and the bar
/// does not name it yet, as on a look's card or a Settings group. It goes
/// last on the left, and the bar keeps it at every width.
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 2:
///   Ctrl+S opens Save's review from any screen.
fn with_save(bar: Bar, node: &str) -> Bar {
    let named = bar.buttons.iter().any(|b| b.key == "Ctrl+S");
    if named || !crate::nav::levels::saves_from(node) {
        return bar;
    }
    save_added(bar)
}

/// `bar`, the bar of the sheet on top at `node`, with `[Ctrl+S] Save`
/// where Ctrl+S opens Save's review there, the bar does not name it yet,
/// and the bar has room for it with no button left out, which `fits`
/// says. Where it has no room, as on Manage configurations at 80
/// columns, the bar leaves the label off, and the key works all the
/// same.
///
/// References:
/// - docs/design-notes/vtium-config/ui-spec/every-screen.md, rule 2:
///   Ctrl+S opens Save's review from any screen.
fn sheet_with_save(app: &App, node: &str, bar: Bar, fits: impl Fn(&Bar) -> bool) -> Bar {
    let on_sheet = app.nav().sheets().last().is_some_and(|s| s.node() == node);
    let named = bar.buttons.iter().any(|b| b.key == "Ctrl+S");
    if !on_sheet || named || !crate::nav::levels::saves_from(node) {
        return bar;
    }
    let with = save_added(bar.clone());
    if fits(&with) { with } else { bar }
}

/// `bar` with Save's button last on the left, before Menu and Quit.
fn save_added(mut bar: Bar) -> Bar {
    let save = contract::row(crate::nav::levels::SAVE).into_iter();
    let at = bar
        .buttons
        .iter()
        .position(|b| b.side == vtium_config_widgets::frame::Side::Right)
        .unwrap_or(bar.buttons.len());
    for (i, button) in Bar::from_rows(save).buttons.into_iter().enumerate() {
        bar.buttons.insert(at + i, button);
    }
    bar
}

/// The first entry a menu of `len` entries shows so that `highlight`
/// stays in view.
fn shown_from(
    area: Rect,
    at: Position,
    opens: Opens,
    len: usize,
    highlight: Option<usize>,
) -> usize {
    let shown = menu::rows_shown(area, at, opens, len, 0).max(1);
    match highlight {
        Some(h) if h >= shown => h + 1 - shown,
        _ => 0,
    }
}
