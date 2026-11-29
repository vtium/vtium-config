//! The console's `cluster-width` rule in the TUI: the shell measures text
//! by the rule the installed vtium.conf set when vtium-config started.
//! Under `single` the console draws a syllable with a spacing vowel sign
//! in one character cell where `double`, the default, gives it two. ratatui
//! lays the syllable out in two cells by Unicode's tables either way, so
//! the Backend counts the syllable by the console's rule to keep the text
//! after it in the columns ratatui gave it. Each test draws a line holding
//! one on the message row, plays the frame's bytes into vtium-term under
//! the console's rule, and reads where the next character lands. vtium
//! reads the key only when it starts, so a Save that changes the key
//! leaves the console, and the measure, as they were until both start
//! again. Each test runs over the screen map's machine and the large
//! machine, at 100×30 and at 80×25.

#![expect(clippy::expect_used, reason = "a test fails by panicking")]

mod common;

use vtium_config_core::document::Installed;
use vtium_config_core::ui::{Effect, Message, Op, Shared};
use vtium_config_tui::app::{App, Event};
use vtium_config_tui::port::Painter;
use vtium_config_tui::save::{Came, Saved};
use vtium_config_widgets::keys::{Code, Key};
use vtium_term::{ClusterWidth, Glyph};

use common::{Machine, SIZES, draw, plain, press};

/// Tamil KA with the spacing vowel sign O: one syllable, which the
/// console draws in one cell under `single` and in two under `double`.
const SYLLABLE: &str = "\u{B95}\u{BCA}";

/// The character after the syllable, whose column the tests read.
const AFTER: &str = "Y";

/// `machine` with `rule` set at the top of its installed vtium.conf
/// before vtium-config starts, where `rule` names one.
fn starting_with(machine: Machine, rule: Option<&str>) -> Shared {
    let fixture = machine.shared();
    let text = fixture
        .document()
        .installed()
        .text
        .clone()
        .unwrap_or_default();
    let text = match rule {
        Some(rule) => format!("cluster-width = {rule}\n{text}"),
        None => text,
    };
    started(fixture, text)
}

/// `fixture` started again with the installed vtium.conf reading `text`.
fn started(fixture: Shared, text: String) -> Shared {
    let mut documents = fixture.documents;
    let installed = Installed {
        text: Some(text),
        ..documents.document().installed().clone()
    };
    documents.refresh(installed);
    let mut shared = Shared::new(documents, fixture.present);
    shared.installs = fixture.installs;
    shared.found = fixture.found;
    shared.fonts = fixture.fonts;
    shared
}

/// Where the message row's syllable and the character after it land.
#[derive(Debug, PartialEq, Eq)]
struct Landed {
    /// The row, and the syllable's column in ratatui's buffer.
    row: u16,
    syllable: u16,
    /// The column ratatui gave the character after the syllable.
    laid_out: u16,
    /// The column a console under `console` shows that character in.
    shown: u16,
    /// Whether the bytes move the cursor between the syllable and the
    /// character after it, which the Backend does where it counts the
    /// syllable one cell narrower than ratatui laid it out.
    repositioned: bool,
}

/// Says the syllable and [`AFTER`] on the message row, draws the frame,
/// and plays its bytes into a console of the App's size under `console`.
fn landed(app: &mut App, console: ClusterWidth) -> Landed {
    app.event(Event::Said(Message {
        line: format!("{SYLLABLE}{AFTER}"),
        more: None,
    }));
    let buf = draw(app);
    let area = buf.area;
    let (row, syllable, laid_out) = (area.top()..area.bottom())
        .find_map(|y| {
            let at = |want: &str| {
                (area.left()..area.right())
                    .find(|&x| buf.cell((x, y)).is_some_and(|c| c.symbol() == want))
            };
            Some((y, at(SYLLABLE)?, at(AFTER)?))
        })
        .expect("a drawn row with the syllable and the character after it");
    let bytes = Painter::new(app.color())
        .expect("a painter")
        .frame(app)
        .expect("a frame");
    let size = app.size();
    let mut terminal = vtium_term::Terminal::new(usize::from(size.cols), usize::from(size.rows), 0);
    terminal.set_cluster_width(console);
    terminal.input(&bytes);
    let screen = terminal.screen();
    let line = screen.line(usize::from(row)).expect("the row");
    let shown = line
        .cells()
        .iter()
        .position(|&c| matches!(line.glyph(c), Glyph::Char('Y')))
        .and_then(|x| u16::try_from(x).ok())
        .expect("the character after the syllable on the console");
    let written = String::from_utf8_lossy(&bytes);
    let repositioned = !written.contains(&format!("{SYLLABLE}{AFTER}"));
    Landed {
        row,
        syllable,
        laid_out,
        shown,
        repositioned,
    }
}

/// Saves the open document with the installed vtium.conf then reading
/// `text`, as the privileged step hands it back, and closes the last
/// screen.
fn save_as(app: &mut App, text: String) {
    let read = app.shared().document().installed().clone();
    assert_eq!(press(app, Key::ctrl('s')), vec![Effect::Desk(Op::Prepare)]);
    app.event(Event::Save(Came::Read(Ok(read.clone()))));
    press(app, Key::ctrl('s'));
    let installed = Installed {
        text: Some(text),
        ..read
    };
    let saved = Saved::done(installed, "installed draft".to_owned()); // not on screen: what the stand-in step said
    app.event(Event::Save(Came::Saved(Ok(saved))));
    press(app, plain(Code::Enter));
}

/// What a console under `rule` shows of the line, as the TUI started under
/// that rule draws it: the character after the syllable in the column
/// ratatui laid out, two cells after the syllable's.
fn assert_in_place(landed: &Landed, rule: ClusterWidth, what: &str) {
    assert_eq!(
        landed.laid_out,
        landed.syllable.saturating_add(2),
        "{what}: {landed:?}"
    );
    assert_eq!(landed.shown, landed.laid_out, "{what}: {landed:?}");
    // the Backend moves the cursor past the cell the console left blank
    // only where it counts the syllable as one cell
    assert_eq!(
        landed.repositioned,
        rule == ClusterWidth::Single,
        "{what}: {landed:?}"
    );
}

#[test]
fn under_single_a_syllable_with_a_spacing_vowel_sign_counts_one_cell_and_shifts_nothing() {
    for machine in Machine::BOTH {
        for size in SIZES {
            for (name, rule) in [
                (None, ClusterWidth::Double),
                (Some("double"), ClusterWidth::Double),
                (Some("single"), ClusterWidth::Single),
            ] {
                let (mut app, _, _) = common::app_on(starting_with(machine, name), size, true);
                let landed = landed(&mut app, rule);
                assert_in_place(&landed, rule, &format!("{machine:?} at {size:?}, {name:?}"));
            }
        }
    }
}

#[test]
fn a_save_that_changes_the_rule_leaves_the_measure_until_vtium_config_starts_again() {
    for machine in Machine::BOTH {
        for size in SIZES {
            for (start, saved, before, after) in [
                (
                    "single",
                    "double",
                    ClusterWidth::Single,
                    ClusterWidth::Double,
                ),
                (
                    "double",
                    "single",
                    ClusterWidth::Double,
                    ClusterWidth::Single,
                ),
            ] {
                let what = format!("{machine:?} at {size:?}, started with {start}, saved {saved}");
                let (mut app, _, _) =
                    common::app_on(starting_with(machine, Some(start)), size, true);
                let text = app
                    .shared()
                    .document()
                    .installed()
                    .text
                    .clone()
                    .unwrap_or_default()
                    .replacen(
                        &format!("cluster-width = {start}"),
                        &format!("cluster-width = {saved}"),
                        1,
                    );
                save_as(&mut app, text.clone());
                // the save went through: the installed file sets the other
                // rule, and the last screen closed
                assert_eq!(
                    app.shared().document().installed().text.as_deref(),
                    Some(text.as_str()),
                    "{what}"
                );
                assert_ne!(app.node(), "any.save.done", "{what}");
                // the console keeps the rule it started with until vtium
                // starts again, and so does the TUI
                assert_in_place(&landed(&mut app, before), before, &what);
                // vtium and vtium-config started again read the saved rule
                let (mut again, _, _) = common::app_on(started(machine.shared(), text), size, true);
                assert_in_place(&landed(&mut again, after), after, &what);
            }
        }
    }
}
