//! The line beside the Effects tab's picture: what the picture shows of
//! the highlighted vtlook or color map, or why it shows the console
//! without it, as the shell keeps it from the preview. The tab draws it
//! on the row under the picture's frame, cut to the frame's width with
//! `…`, at 100×30 and 80×25 on the screen map's machine and the large
//! one.
//!
//! References:
//! - ADR-1201 D4: the line beside the picture of the console.
//! - ADR-1205 D8: the Effects tab's picture drawn through the effect.

mod common;

use common::{SIZES, act, machines, rows_of, screen};
use vtium_config_core::ui::Message;
use vtium_config_tab_effects::Effects;

#[test]
fn the_line_beside_the_picture_stands_under_its_frame() {
    const LINE: &str = "amber, as the console draws it through the vtlook's filters, on the sample screen in the console's own font.";
    for (machine, build) in machines() {
        for (w, h) in SIZES {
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
            let caption = rows
                .get(bottom + 1)
                .and_then(|r| r.split_once('│'))
                .map_or("", |(_, c)| c.trim());
            let shown = caption.trim_end_matches('…');
            assert!(
                caption.ends_with('…') && LINE.starts_with(shown) && shown.len() > 40,
                "{machine} at {w}×{h}: {caption:?}\n{}",
                rows.join("\n")
            );
        }
    }
}
