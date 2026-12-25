//! The top row: the File and Actions menus, each marked ▾, a bar, the six
//! tabs, and at the right the open document's facts. Each menu's and each
//! tab's Alt letter is drawn bold and underlined, the open tab and an open
//! menu's name in reverse video.
//!
//! The facts read `padnoir ● 35 not saved · 3 problems`: the document's
//! name, ● while it holds changes not saved, the count of those changes,
//! and the count of problems the check finds. While a macro plays, "scratch
//! copy" or LIVE follows the name. On a narrow screen the row makes room
//! in this order, and keeps each count: the tabs close up to one space
//! apart, the name shortens and ends in `…`, the name goes, and then the
//! menus lose their ▾ and the counts their ●, since "1 not saved" says
//! what ● says, and a comma joins the counts, as in `1 not saved, 1
//! problem` at 80 columns. Where the two counts do not fit beside each
//! other even so, ● comes back before the number of changes in place of
//! its words, as in `● 1284, 57 problems`, and then the problems lose
//! their word too, as in `● 1284, 57`. Where even the numbers do not fit,
//! the mode goes, and on a row narrower than 80 columns the counts go
//! whole from the end, so no word is ever cut. Each count opens what it
//! counts, and a count that cannot be opened is not drawn.
//!
//! References:
//! - The UI spec's every-screen.md, rule 18: at 80 columns the top row
//!   shortens the draft's name before it drops a word, and always shows
//!   each count.
//! - ADR-1403 D11, "The frame": the top row's menus, tabs and facts, the
//!   order in which the facts shorten, and that each count opens what it
//!   counts.
//! - ADR-1403 D11, "Alt letters": F, A, N, E, L, O, S and H, bold and
//!   underlined, which stay under `NO_COLOR` because they are attributes.
//! - ADR-1208 D5: "scratch copy" and LIVE in the top row, through the
//!   roles `scratch-copy` and `live`.

use ratatui_core::layout::Rect;

use super::words;
use crate::roles::Role;
use vtium_widgets::paint::{Run, lettered, width};

/// One of the top row's two menus.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MenuName {
    /// File, on Alt+F: what a person does with the configuration as a
    /// document.
    File,
    /// Actions, on Alt+A: what acts at once on the machine or the console.
    Actions,
}

impl MenuName {
    /// The menu's name on the top row.
    pub const fn name(self) -> &'static str {
        match self {
            MenuName::File => "File",
            MenuName::Actions => "Actions",
        }
    }

    /// The menu's Alt letter.
    pub const fn letter(self) -> char {
        match self {
            MenuName::File => 'f',
            MenuName::Actions => 'a',
        }
    }
}

/// A tab's name on the top row and its Alt letter, as the tab's
/// [`crate::tab::Tab`] gives them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TabName<'a> {
    /// The tab's name, such as `Fonts`.
    pub name: &'a str,
    /// The letter that, with Alt, goes to the tab, such as `n` for Fonts.
    /// The first letter of the name that matches it, in either case, is
    /// drawn bold and underlined.
    pub letter: char,
}

/// What a macro's run makes of the document, which the top row says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// The macro plays on a scratch copy, so nothing reaches /etc.
    ScratchCopy,
    /// The macro plays live, on the real configuration.
    Live,
}

/// A count of the top row and whether a click can open what it counts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Count {
    /// How many there are. A count of nothing is not drawn.
    pub n: usize,
    /// Whether a click on the count, or its key, can open what it counts
    /// here. A count that cannot be opened is not drawn.
    pub opens: bool,
}

impl Count {
    /// `n`, which a click opens.
    pub const fn opening(n: usize) -> Count {
        Count { n, opens: true }
    }

    fn shown(self) -> bool {
        self.n > 0 && self.opens
    }
}

/// The open document's facts at the right of the top row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Facts<'a> {
    /// The document's name, such as `padnoir`.
    pub name: &'a str,
    /// What a macro's run makes of the document, while one plays.
    pub mode: Option<Mode>,
    /// The changes the document holds against the installed file. ●
    /// shows whenever there is one, and the count opens Show changes.
    pub not_saved: Count,
    /// The problems the check finds, which open the Problems list.
    pub problems: Count,
}

/// What the top row shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TopRow<'a> {
    /// The tabs, in the top row's order.
    pub tabs: &'a [TabName<'a>],
    /// The index of the open tab.
    pub open_tab: usize,
    /// The menu that is open, whose name is drawn as highlighted.
    pub open_menu: Option<MenuName>,
    /// The document's facts.
    pub facts: Facts<'a>,
}

/// The top row as it is drawn, and its places.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TopLayout {
    pub runs: Vec<Run>,
    pub menus: [Rect; 2],
    pub tabs: Vec<Rect>,
    pub not_saved: Option<Rect>,
    pub problems: Option<Rect>,
}

/// A piece of the facts: its text, its role, and which count it is, if a
/// click opens it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Piece {
    text: String,
    role: Role,
    count: Option<Which>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Which {
    NotSaved,
    Problems,
}

fn piece(text: impl Into<String>, role: Role) -> Piece {
    Piece {
        text: text.into(),
        role,
        count: None,
    }
}

/// How a form of the top row shows the counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Changes {
    /// ● and the count, as in `● 35 not saved · 3 problems`.
    Dot,
    /// The counts with their words, as in `35 not saved, 3 problems`, a
    /// comma between them.
    Count,
    /// ● and the number of changes, as in `● 35, 3 problems`, since ●
    /// says what "not saved" says.
    Number,
    /// ● and the numbers alone, as in `● 35, 3`.
    Numbers,
}

/// The facts as pieces: `name`, where the row shows one, the mode, and the
/// counts as `changes` says. ● stands alone where the count not saved
/// cannot be opened.
fn facts(f: &Facts<'_>, name: Option<&str>, changes: Changes) -> Vec<Piece> {
    let mut out: Vec<Piece> = Vec::new();
    if let Some(name) = name.filter(|n| !n.is_empty()) {
        out.push(piece(name, Role::Facts));
    }
    if let Some(mode) = f.mode {
        if !out.is_empty() {
            out.push(piece(" · ", Role::Facts));
        }
        out.push(match mode {
            Mode::ScratchCopy => piece(words::SCRATCH_COPY, Role::ScratchCopy),
            Mode::Live => piece("LIVE", Role::Live),
        });
    }
    if f.not_saved.n > 0 {
        if !out.is_empty() {
            out.push(piece(" ", Role::Facts));
        }
        let counted = f.not_saved.opens;
        if changes == Changes::Dot || !counted {
            out.push(piece("●", Role::Facts));
            if counted {
                out.push(piece(" ", Role::Facts));
            }
        }
        if counted {
            let n = f.not_saved.n;
            let text = match changes {
                Changes::Dot | Changes::Count => words::not_saved(n),
                Changes::Number | Changes::Numbers => format!("● {n}"),
            };
            out.push(Piece {
                text,
                role: Role::NotSaved,
                count: Some(Which::NotSaved),
            });
        }
    }
    if f.problems.shown() {
        // the comma takes a cell less than ` · `
        let after_count = out.last().is_some_and(|p| p.count == Some(Which::NotSaved));
        if changes != Changes::Dot && after_count {
            out.push(piece(", ", Role::Facts));
        } else if !out.is_empty() {
            out.push(piece(" · ", Role::Facts));
        }
        let n = f.problems.n;
        let text = if changes == Changes::Numbers {
            n.to_string()
        } else {
            format!("{n} {}", if n == 1 { "problem" } else { "problems" })
        };
        out.push(Piece {
            text,
            role: Role::Problems,
            count: Some(Which::Problems),
        });
    }
    out
}

/// How a form of the top row shows the document's name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Name {
    Whole,
    /// Its first characters and `…`, as many as the row has room for.
    Short,
    Gone,
}

/// The fewest characters of a shortened name, before its `…`. A shorter
/// part says too little to tell one name from another.
const SHORT_NAME_MIN: usize = 3;

/// `name` shortened to `cells` cells with `…` at its end, where it is
/// wider than that and keeps at least [`SHORT_NAME_MIN`] characters.
fn shortened(name: &str, cells: u16) -> Option<String> {
    if width(name) <= cells {
        return None;
    }
    let mut out = String::new();
    let mut used = 1u16;
    let mut kept = 0usize;
    for c in name.chars() {
        let w = width(c.encode_utf8(&mut [0; 4]));
        if used.saturating_add(w) > cells {
            break;
        }
        out.push(c);
        used = used.saturating_add(w);
        kept += 1;
    }
    (kept >= SHORT_NAME_MIN).then(|| format!("{out}…"))
}

fn pieces_width(pieces: &[Piece]) -> u16 {
    pieces
        .iter()
        .fold(0u16, |n, p| n.saturating_add(width(&p.text)))
}

/// The menus' and tabs' part of the row, with the tabs `gap` cells apart
/// and each menu's ▾ where `marks` holds: its runs, the menus' places, the
/// tabs' places, and the column after the last tab's name.
fn menus_and_tabs(
    row: Rect,
    top: &TopRow<'_>,
    gap: u16,
    marks: bool,
) -> (Vec<Run>, [Rect; 2], Vec<Rect>, u16) {
    let y = row.y;
    let mut runs = Vec::new();
    let mut x = row.x;
    let mut menus = [Rect::default(); 2];
    for (place, menu) in menus.iter_mut().zip([MenuName::File, MenuName::Actions]) {
        let text = if marks {
            format!(" {} ▾ ", menu.name())
        } else {
            format!(" {} ", menu.name())
        };
        let w = width(&text);
        let open = top.open_menu == Some(menu);
        let base = if open {
            Role::MenuHighlight
        } else {
            Role::MenuBar
        };
        runs.extend(lettered(x, y, &text, menu.letter(), base.look()));
        *place = Rect::new(x, y, w, 1);
        x = x.saturating_add(w);
    }
    runs.push(Run::new(x, y, "│", Role::MenuBar.look()));
    x = x.saturating_add(1);
    // Each tab's name starts a gap after the last, with one cell of the
    // gap as its leading pad: the open tab's reverse video covers that
    // pad, the name and one cell after it.
    let mut names: Vec<(u16, &str, char)> = Vec::new();
    let mut at = x.saturating_add(1);
    for tab in top.tabs {
        names.push((at, tab.name, tab.letter));
        at = at.saturating_add(width(tab.name)).saturating_add(gap);
    }
    let end = names
        .last()
        .map_or(x, |(at, name, _)| at.saturating_add(width(name)));
    let mut tabs = Vec::new();
    for (i, (at, name, letter)) in names.iter().enumerate() {
        let open = i == top.open_tab;
        let lead = at.saturating_sub(1);
        if open {
            let text = format!(" {name} ");
            runs.extend(lettered(lead, y, &text, *letter, Role::TabOpen.look()));
        } else {
            runs.extend(lettered(*at, y, name, *letter, Role::Tab.look()));
        }
        // The places tile the row: from a tab's leading pad to the next
        // tab's, and the last one cell past its name.
        let next = names
            .get(i.saturating_add(1))
            .map_or(at.saturating_add(width(name)).saturating_add(1), |n| {
                n.0.saturating_sub(1)
            });
        tabs.push(Rect::new(lead, y, next.saturating_sub(lead), 1).intersection(row));
    }
    let menus = menus.map(|r| r.intersection(row));
    (runs, menus, tabs, end)
}

/// The top row in `row`.
pub(crate) fn layout(row: Rect, top: &TopRow<'_>) -> TopLayout {
    let right = row.right();
    let f = &top.facts;
    // The forms of the row, widest first: the facts in full, with the tabs
    // closed up, with the name shortened, without the name, without the
    // menus' ▾ and the ●, then with ● and the number of changes, and last
    // with ● and the numbers alone, so each count shows.
    let forms = [
        (Name::Whole, 2, true, Changes::Dot),
        (Name::Whole, 1, true, Changes::Dot),
        (Name::Short, 1, true, Changes::Dot),
        (Name::Gone, 1, true, Changes::Dot),
        (Name::Gone, 1, false, Changes::Count),
        (Name::Gone, 1, false, Changes::Number),
        (Name::Gone, 1, false, Changes::Numbers),
    ];
    let mut chosen = None;
    for (name, gap, marks, changes) in forms {
        let (runs, menus, tabs, end) = menus_and_tabs(row, top, gap, marks);
        // the cells the facts may take, with a blank before them
        let room = right.saturating_sub(end).saturating_sub(1);
        let name = match name {
            Name::Whole => Some(f.name.to_owned()),
            Name::Short => {
                let rest = pieces_width(&facts(f, None, changes)).saturating_add(1);
                shortened(f.name, room.saturating_sub(rest))
            }
            Name::Gone => None,
        };
        let pieces = facts(f, name.as_deref(), changes);
        if pieces_width(&pieces) <= room {
            chosen = Some((runs, menus, tabs, end, pieces));
            break;
        }
    }
    let (mut runs, menus, tabs, end, mut pieces) = match chosen {
        Some(c) => c,
        None => {
            let (runs, menus, tabs, end) = menus_and_tabs(row, top, 1, true);
            (runs, menus, tabs, end, facts(f, None, Changes::Numbers))
        }
    };
    // Where even the shortest form does not fit, the mode goes first, so
    // the counts show, and then on a row narrower than 80 columns the
    // counts go from the end, whole, so no word is ever cut.
    let room = right.saturating_sub(end.saturating_add(1));
    if pieces_width(&pieces) > room
        && let Some(at) = pieces
            .iter()
            .position(|p| matches!(p.role, Role::Live | Role::ScratchCopy))
    {
        pieces.remove(at);
        // the blank or ` · ` that joined the mode to the counts
        if pieces
            .get(at)
            .is_some_and(|p| p.count.is_none() && p.role == Role::Facts && p.text != "●")
        {
            pieces.remove(at);
        }
    }
    while pieces_width(&pieces) > room {
        pieces.pop();
        while pieces
            .last()
            .is_some_and(|p| p.count.is_none() && p.role == Role::Facts)
        {
            pieces.pop();
        }
    }
    let mut x = right.saturating_sub(pieces_width(&pieces));
    let (mut not_saved, mut problems) = (None, None);
    for p in pieces {
        let run = Run::new(x, row.y, p.text, p.role.look());
        match p.count {
            Some(Which::NotSaved) => not_saved = Some(run.rect()),
            Some(Which::Problems) => problems = Some(run.rect()),
            None => {}
        }
        x = x.saturating_add(run.width());
        runs.push(run);
    }
    TopLayout {
        runs,
        menus,
        tabs,
        not_saved,
        problems,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_letter_is_found_in_either_case_and_only_once() {
        let runs = lettered(3, 0, "Effects", 'e', Role::Tab.look());
        assert_eq!(runs.len(), 2);
        assert_eq!(runs.first().map(|r| (r.x, r.text.as_str())), Some((3, "E")));
        assert_eq!(
            runs.get(1).map(|r| (r.x, r.text.as_str())),
            Some((4, "ffects"))
        );
        let runs = lettered(0, 0, "Fonts", 'n', Role::Tab.look());
        assert_eq!(runs.get(1).map(|r| (r.x, r.text.as_str())), Some((2, "n")));
        assert_eq!(lettered(0, 0, "Help", 'z', Role::Tab.look()).len(), 1);
    }

    #[test]
    fn one_problem_is_a_problem() {
        let f = Facts {
            name: "padnoir",
            mode: None,
            not_saved: Count::default(),
            problems: Count::opening(1),
        };
        let text: String = facts(&f, Some(f.name), Changes::Dot)
            .into_iter()
            .map(|p| p.text)
            .collect();
        assert_eq!(text, "padnoir · 1 problem");
    }

    fn row_at(cols: u16, name: &str, not_saved: usize, problems: usize) -> String {
        row_with(cols, name, None, not_saved, problems)
    }

    fn row_with(
        cols: u16,
        name: &str,
        mode: Option<Mode>,
        not_saved: usize,
        problems: usize,
    ) -> String {
        let tabs = ["Fonts", "Effects", "Looks", "Flow", "Settings", "Help"]
            .map(|name| TabName { name, letter: 'x' });
        let top = TopRow {
            tabs: &tabs,
            open_tab: 0,
            open_menu: None,
            facts: Facts {
                name,
                mode,
                not_saved: Count::opening(not_saved),
                problems: Count::opening(problems),
            },
        };
        let laid = layout(Rect::new(0, 0, cols, 1), &top);
        let mut cells = vec![' '; usize::from(cols)];
        for run in &laid.runs {
            for (i, c) in run.text.chars().enumerate() {
                if let Some(cell) = cells.get_mut(usize::from(run.x) + i) {
                    *cell = c;
                }
            }
        }
        cells.into_iter().collect::<String>().trim_end().to_owned()
    }

    /// At 80 columns the row shows each count, and shortens the name before
    /// it drops it.
    ///
    /// References:
    /// - The UI spec's every-screen.md, rule 18: the top row keeps its
    ///   counts.
    #[test]
    fn at_80_columns_the_row_keeps_each_count_and_shortens_the_name_first() {
        let both = row_at(80, "", 1, 1);
        assert!(both.ends_with("1 not saved, 1 problem"), "{both}");
        let many = row_at(80, "", 1, 57);
        assert!(many.ends_with("1 not saved, 57 problems"), "{many}");
        let more = row_at(80, "", 35, 3);
        assert!(more.ends_with("35 not saved, 3 problems"), "{more}");
        let named = row_at(80, "workstation", 1, 0);
        assert!(named.ends_with("works… ● 1 not saved"), "{named}");
        let short = row_at(80, "lab", 2, 0);
        assert!(short.ends_with("lab ● 2 not saved"), "{short}");
        let wide = row_at(100, "workstation", 1, 1);
        assert!(
            wide.ends_with("workstation ● 1 not saved · 1 problem"),
            "{wide}"
        );
    }

    /// At 80 columns each count shows however wide it is: the counts'
    /// words go before the numbers, and the mode before a count.
    ///
    /// References:
    /// - The UI spec's every-screen.md, rule 18: the top row always shows
    ///   each count.
    #[test]
    fn at_80_columns_the_widest_counts_keep_their_numbers() {
        let name = "lab-bench-00-display-wall-with-ten-gpus";
        let live = row_with(80, name, Some(Mode::Live), 1284, 57);
        assert!(live.ends_with("LIVE ● 1284, 57 problems"), "{live}");
        let wider = row_with(80, name, Some(Mode::Live), 99_999, 9_999);
        assert!(wider.ends_with("LIVE ● 99999, 9999"), "{wider}");
        for digits in 1..=8u32 {
            let n = 10usize.pow(digits) - 1;
            for mode in [None, Some(Mode::Live), Some(Mode::ScratchCopy)] {
                let row = row_with(80, name, mode, n, n);
                assert!(
                    row.contains(&format!("● {n}")) || row.contains(&format!("{n} not saved")),
                    "{row}"
                );
                assert!(
                    [format!(" {n}"), format!(" {n} problems")]
                        .iter()
                        .any(|end| row.ends_with(end.as_str())),
                    "{row}"
                );
            }
        }
    }
}
