use ratatui_core::backend::TestBackend;
use ratatui_core::terminal::Terminal;
use vtium_config_tui::app::App;

/// Draw one frame. The scenarios inspect styles and wide cells directly.
/// The other tests read the text as it appears on the test backend.
pub fn draw(app: &App) -> Terminal<TestBackend> {
    let size = app.size();
    let mut terminal = Terminal::new(TestBackend::new(size.cols, size.rows))
        .unwrap_or_else(|e| panic!("a test terminal: {e}"));
    terminal
        .draw(|f| vtium_config_tui::view::draw(app, f))
        .unwrap_or_else(|e| panic!("a frame: {e}"));
    terminal
}
