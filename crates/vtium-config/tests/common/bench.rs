//! The font tests drive the editor directly and supply their own replies.

#[path = "screen.rs"]
mod screen;

use vtium_config_core::ui::{Effect, Op, Shared, shared::FontReads};
use vtium_config_tui::app::{App, Event, Size};
use vtium_config_widgets::keys::{Code, Key};

pub struct Bench {
    pub app: App,
    /// The answer to Read fonts again, when the test supplies one.
    pub reread: Option<FontReads>,
}

impl Bench {
    /// Start on Fonts and draw the first frame before reading a key.
    pub fn new(shared: Shared, (cols, rows): (u16, u16)) -> Self {
        let tabs = vtium_config::start::tabs(true, vtium_config::start::Start::Tabs, &shared);
        let size = Size::grid(cols, rows);
        let mut bench = Self {
            app: App::new(tabs, shared, size, true),
            reread: None,
        };
        bench.app.go_to_tab(0);
        bench.event(Event::Resize(size));
        screen::draw(&bench.app);
        bench
    }

    pub fn event(&mut self, event: Event) {
        let mut queue: std::collections::VecDeque<_> = self.app.event(event).into();
        while let Some(effect) = queue.pop_front() {
            if let Effect::Desk(Op::Fonts) = effect
                && let Some(reads) = &self.reread
            {
                queue.extend(self.app.event(Event::FontReads(reads.clone())));
            }
        }
    }

    fn press(&mut self, key: Key) {
        self.event(Event::Key(key));
        screen::draw(&self.app);
    }

    pub fn keys(&mut self, script: &str) {
        for name in script.split_whitespace() {
            self.press(Key::named(name).unwrap_or_else(|| panic!("no key is named {name}")));
        }
    }

    pub fn typing(&mut self, text: &str) {
        for c in text.chars() {
            self.press(Key::plain(Code::Char(c)));
        }
    }

    pub fn screen(&self) -> String {
        screen::text(&self.app)
    }
}
