#[path = "frame.rs"]
mod frame;

pub(super) use frame::draw;

use vtium_config_tui::app::App;

/// One line per row, with trailing spaces removed.
pub fn text(app: &App) -> String {
    let terminal = draw(app);
    let buf = terminal.backend().buffer();
    let a = buf.area;
    (a.y..a.bottom())
        .map(|y| {
            let row: String = (a.x..a.right())
                .map(|x| buf.cell((x, y)).map_or(" ", |c| c.symbol()))
                .collect();
            format!("{}\n", row.trim_end())
        })
        .collect()
}
