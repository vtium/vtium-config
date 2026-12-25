//! The key table and the action bar must agree on the name of each key.

use vtium_config_widgets::keys::{Code, Key, Mods};

#[test]
fn a_key_named_as_the_key_table_writes_it_reads_back_in_the_bar_s_form() {
    for (name, bar, key) in [
        ("Ctrl-S", "Ctrl+S", Key::ctrl('s')),
        ("Ctrl-Z", "Ctrl+Z", Key::ctrl('z')),
        ("Alt-O", "Alt+O", Key::alt('o')),
        ("F10", "F10", Key::plain(Code::F(10))),
        ("F1", "F1", Key::plain(Code::F(1))),
        ("Delete", "Del", Key::plain(Code::Delete)),
        ("PgUp", "PgUp", Key::plain(Code::PageUp)),
        (
            "Shift-Tab",
            "Shift+Tab",
            Key::plain(Code::Tab).with(Mods::SHIFT),
        ),
        ("Space", "Space", Key::char(' ')),
        ("Esc", "Esc", Key::ESCAPE),
        ("q", "q", Key::char('q')),
        ("?", "?", Key::char('?')),
    ] {
        assert_eq!(Key::named(name), Some(key), "{name}");
        assert_eq!(key.bar_form(), bar, "{name}");
        assert_eq!(
            vtium_config_widgets::contract::bar_form(name),
            bar,
            "{name}: the contract's bar form"
        );
    }
    for not_a_key in [
        "any letter",
        "Click on a choice",
        "Up, Down",
        "Hyper-X",
        "F13",
    ] {
        assert_eq!(Key::named(not_a_key), None, "{not_a_key}");
    }
}
