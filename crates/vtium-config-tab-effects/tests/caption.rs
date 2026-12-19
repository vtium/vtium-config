//! The line beside the Effects tab's picture: what the picture shows of
//! the highlighted vtlook or color map, or why it shows the console
//! without it, as the shell keeps it from the preview. The tab draws it
//! on the rows under the picture's frame, wrapped to the frame's width so
//! it ends with its last word, at 100×30 and 80×25 on the screen map's
//! machine and the large one.
//!
//! References:
//! - ADR-1201 D4: the line beside the picture of the console.
//! - ADR-1205 D8: the Effects tab's picture drawn through the effect.
//! - The UI spec's every-screen.md, rules 15 and 16: a text wraps inside
//!   its column, and a message never ends in an ellipsis.

mod common;

use common::{SIZES, act, machines, repeat, rows_of, screen};
use vtium_config_core::preview::words::effect_left_out;
use vtium_config_core::ui::Message;
use vtium_config_tab_effects::Effects;
use vtium_config_widgets::tab::Tab;

/// The text on the rows under the picture's frame, whose bottom row is
/// `bottom`, each row's part right of the list's rule, joined with spaces.
fn under_frame(rows: &[String], bottom: usize) -> String {
    rows.iter()
        .skip(bottom + 1)
        .map(|r| r.split_once('│').map_or("", |(_, c)| c.trim()))
        .take_while(|c| !c.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn the_line_beside_the_picture_stands_under_its_frame() {
    const LINE: &str = "amber, as the console draws it through the vtlook's filters, on the sample screen in the console's own font.";
    for (machine, build) in machines() {
        for (w, h) in SIZES.into_iter().chain([(160, 41)]) {
            let mut shared = build();
            let mut tab = Effects::new(true);
            screen(&tab, &shared, w, h, true);
            act(&mut tab, &shared, "down.view");
            act(&mut tab, &shared, "down.view");
            screen(&tab, &shared, w, h, true);
            shared.pictures.line = Some(Message {
                line: LINE.to_owned(),
                more: None,
            });
            let rows = rows_of(&screen(&tab, &shared, w, h, true));
            let bottom = rows
                .iter()
                .position(|r| r.contains("│ └─"))
                .unwrap_or_else(|| panic!("{machine} at {w}×{h}: no frame\n{}", rows.join("\n")));
            // The last two rows are the divider and the key bar.
            assert!(
                rows[rows.len() - 3].trim_end().ends_with("font."),
                "{machine} at {w}×{h}"
            );
            assert_eq!(
                under_frame(&rows, bottom),
                LINE,
                "{machine} at {w}×{h}\n{}",
                rows.join("\n")
            );
        }
    }
}

// Where no GL context opens, the line under the picture of the crt
// preset says so first: no GPU here, and the picture leaves out the
// spatial filters only the GPU path draws.
#[test]
fn the_line_under_a_picture_drawn_with_no_gpu_says_so() {
    let left_out = ["curvature".to_owned(), "glow".to_owned()];
    let said = effect_left_out("crt", &left_out, true);
    let build = machines()
        .into_iter()
        .find(|(m, _)| *m == "map")
        .map(|(_, b)| b)
        .unwrap_or_else(|| panic!("the screen map's machine"));
    for (w, h) in SIZES.into_iter().chain([(160, 41)]) {
        let mut shared = build();
        let mut tab = Effects::new(true);
        screen(&tab, &shared, w, h, true);
        let at = tab
            .find_items(&shared)
            .iter()
            .position(|i| i.name == "crt")
            .unwrap_or_else(|| panic!("no crt"));
        repeat(&mut tab, &shared, "down.view", at + 1);
        screen(&tab, &shared, w, h, true);
        shared.pictures.line = Some(said.clone());
        let rows = rows_of(&screen(&tab, &shared, w, h, true));
        let bottom = rows
            .iter()
            .position(|r| r.contains("│ └─"))
            .unwrap_or_else(|| panic!("at {w}×{h}: no frame\n{}", rows.join("\n")));
        let caption = under_frame(&rows, bottom);
        assert!(
            caption.starts_with("No GPU here"),
            "at {w}×{h}: {caption:?}"
        );
        assert_eq!(caption, said.line, "at {w}×{h}\n{}", rows.join("\n"));
    }
}
