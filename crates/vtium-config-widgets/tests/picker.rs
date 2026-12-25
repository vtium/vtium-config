//! A directory picker supplies its own search fields and menu.

use std::borrow::Cow;

use ratatui_core::buffer::Buffer;
use ratatui_core::layout::{Position, Rect};
use ratatui_core::style::Modifier;
use vtium_config_widgets::keys::{Code, Key};
use vtium_config_widgets::list_box::{Choices, ListBox, Outcome};
use vtium_config_widgets::menu::{self, Entry, Item, MenuHit, Open, Opens, Pick, Pull};
use vtium_config_widgets::search;

struct Folders(&'static [&'static str]);

impl Choices<usize> for Folders {
    fn count(&self) -> usize {
        self.0.len()
    }

    fn text(&self, choice: usize) -> Cow<'_, str> {
        Cow::Borrowed(self.0[choice])
    }

    fn current(&self) -> Option<usize> {
        None
    }

    fn keep(&self, choice: usize) -> usize {
        choice
    }
}

impl search::Searchable for Folders {
    fn fields(&self) -> &'static [&'static str] {
        &["folder", "extension"]
    }

    fn count(&self) -> usize {
        self.0.len()
    }

    fn text(&self, item: usize, field: usize) -> Option<Cow<'_, str>> {
        let name = *self.0.get(item)?;
        match (field, name) {
            (0, _) => Some(Cow::Borrowed(name)),
            (1, "Music") => Some(Cow::Borrowed("ogg")),
            (1, "Books") => Some(Cow::Borrowed("epub")),
            _ => None,
        }
    }
}

#[test]
fn a_directory_picker_opens_a_menu_and_filters_its_own_list() {
    let area = Rect::new(0, 0, 80, 25);
    let mut buf = Buffer::empty(area);
    let entries = [Entry::Item(Item::new("Browse").letter('B'))];
    let menu = menu::layout(
        area,
        &Open {
            at: Position::new(0, 0),
            opens: Opens::Down,
            menu: Pull::new(&entries).highlight(0),
            sub: None,
        },
    );
    menu.draw(&mut buf, false);
    let (row, _) = menu.places().items[0];
    let at = Position::new(row.x + 1, row.y);
    assert_eq!(menu.places().hit(at), MenuHit::Item(Pick::Item(0)));
    let letter = buf
        .content
        .iter()
        .find(|cell| cell.symbol() == "B")
        .expect("Browse");
    assert!(
        letter
            .modifier
            .contains(Modifier::REVERSED | Modifier::BOLD | Modifier::UNDERLINED)
    );

    let folders = Folders(&["Music", "Books"]);
    let mut search = search::Search::open(&folders, None);
    assert_eq!(search.help(), "folder, extension");
    search.key(&Key::char('e'));
    assert_eq!(search.matches(), [1]);

    let rect = Rect::new(0, 0, 32, 4);
    let mut list = ListBox::open(&["folder"], "検索", &folders);
    let short = Rect::new(0, 0, 32, 3);
    let hint = list
        .draw(&folders, &mut buf, short, false)
        .search
        .expect("the list scrolls");
    assert_eq!(hint.width, 4);
    assert_eq!(buf[(hint.x, hint.y)].symbol(), "検");
    assert_eq!(
        list.click(Position::new(hint.right() - 1, hint.y), &folders, short),
        Outcome::Searched
    );
    list.key(&Key::plain(Code::Escape), &folders, short);
    assert!(!list.offers_search(&folders, rect));
    assert_eq!(list.key(&Key::char('?'), &folders, rect), Outcome::Searched);
    list.key(&Key::char('b'), &folders, rect);
    let filter = list.filter().expect("the list has a search");
    assert_eq!(filter.help(), "folder");
    assert_eq!(filter.matches(), [1]);
    let cursor = search::row::draw(filter, &mut buf, Rect::new(0, 5, 80, 1), false);
    assert_eq!(buf[cursor].symbol(), "_");
    let places = list.draw(&folders, &mut buf, rect, false);
    assert_eq!(places.rows.len(), 1);
    assert_eq!(places.rows[0].1, 1);
    let changed = Folders(&["Books", "Music"]);
    list.replace_choices(&changed);
    assert_eq!(list.highlight(), 0);
    assert_eq!(list.filter().expect("still searching").matches(), [0]);
    // Closing that search leaves a list that can open it again.
    list.key(&Key::plain(Code::Escape), &changed, rect);
    assert_eq!(list.key(&Key::char('?'), &changed, rect), Outcome::Searched);
    assert_eq!(
        list.key(&Key::plain(Code::Enter), &changed, rect),
        Outcome::Kept(0)
    );
}
