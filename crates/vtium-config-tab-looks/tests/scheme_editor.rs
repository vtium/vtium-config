//! The color scheme editor on the Looks tab, driven through its `Tab`
//! methods on the screen map's machine and the large one, with each
//! screen drawn at 100×30 and 80×25: the arrows move through the two
//! columns of colors; a color picked from its list box or typed as hex is
//! one change, which Undo takes back, written into the scheme's text with
//! its comments kept; a typed text that is no color is refused with the
//! reason and stays typed; the cursor and the selection can be set and
//! unset; a color set to the value it has changes nothing; a shipped
//! scheme's copy is what the editor changes; and a scheme that does not
//! read opens no list.
//!
//! References:
//! - ADR-1403 D11, "The tabs' layouts", the Looks bullet's notes on color schemes: the editor.
//! - ADR-1205 D10, "The file format": the keys a scheme's text sets.

mod common;

use common::{SIZES, act, apply, go_to, machines, one_change, rows_of, screen, type_in};
use vtium_config_core::drafts::FritEdit;
use vtium_config_core::ui::{Change as UiChange, Command, Shared};
use vtium_config_tab_looks::Looks;
use vtium_config_tab_looks::forms::scheme::Form;
use vtium_config_tab_looks::list::Item;
use vtium_config_tab_looks::schemes::editor::{self, Slot};
use vtium_config_tab_looks::schemes::{self, Kind};
use vtium_config_tab_looks::words;
use vtium_config_widgets::tab::Tab;
use vtium_term::{Palette, Rgb};

/// The message lines `commands` put on the message line.
fn said(commands: &[Command]) -> Vec<String> {
    commands
        .iter()
        .filter_map(|c| match c {
            Command::Change(UiChange::Say(m)) => Some(m.line.clone()),
            _ => None,
        })
        .collect()
}

/// The editor open on the first scheme of `kind` that `pick` keeps by
/// name, drawn at both sizes; and that scheme's name.
fn editing(shared: &Shared, pick: impl Fn(&str) -> bool) -> (Looks, String) {
    let mut tab = Looks::new(true);
    screen(&tab, shared, 100, 30, true);
    go_to(&mut tab, shared, |i| {
        matches!(i, Item::Scheme(s) if schemes::kind(shared, s) == Kind::Own
            && pick(&schemes::name(shared, s)))
    });
    let Some(Item::Scheme(s)) = tab.highlighted(shared) else {
        panic!("no scheme of your own");
    };
    let name = schemes::name(shared, &s);
    assert!(act(&mut tab, shared, "e.view.resources").is_empty());
    assert_eq!(tab.node(), "looks.scheme-edit");
    drawn(&tab, shared);
    (tab, name)
}

/// The editor on the first of the person's own schemes that reads.
fn on_own(shared: &Shared) -> (Looks, String) {
    editing(shared, |n| matches!(editor::colors(shared, n), Some(Ok(_))))
}

/// The editor's highlighted color.
fn slot(tab: &Looks) -> Slot {
    match tab.scheme_form() {
        Some(Form::Editing(ed)) => ed.slot(),
        other => panic!("the editor is not open: {other:?}"),
    }
}

/// The screen at both sizes, the last one's text.
fn drawn(tab: &Looks, shared: &Shared) -> String {
    let mut text = String::new();
    for (w, h) in SIZES {
        text = rows_of(&screen(tab, shared, w, h, true)).join("\n");
    }
    text
}

/// The colors of the scheme `name` as the document holds them.
fn colors(shared: &Shared, name: &str) -> Palette {
    match editor::colors(shared, name) {
        Some(Ok(p)) => p,
        other => panic!("{name} does not read: {other:?}"),
    }
}

/// The text the document keeps for the scheme `name`.
fn kept(shared: &Shared, name: &str) -> String {
    shared
        .document()
        .content()
        .schemes
        .kept
        .get(name)
        .cloned()
        .unwrap_or_default()
}

#[test]
fn the_arrows_move_through_the_two_columns_of_colors() {
    for (machine, build) in machines() {
        let shared = build();
        let (mut tab, _) = on_own(&shared);
        let mut walk = |row: &'static str, want: Slot| {
            act(&mut tab, &shared, row);
            assert_eq!(slot(&tab), want, "{machine}: {row}");
        };
        walk("up.layer.scheme-edit", Slot::Color(0));
        walk("right.layer.scheme-edit", Slot::Color(8));
        walk("right.layer.scheme-edit", Slot::Color(8));
        walk("left.layer.scheme-edit", Slot::Color(0));
        for n in 1..8 {
            walk("down.layer.scheme-edit", Slot::Color(n));
        }
        walk("down.layer.scheme-edit", Slot::Foreground);
        walk("down.layer.scheme-edit", Slot::Cursor);
        walk("down.layer.scheme-edit", Slot::Cursor);
        walk("right.layer.scheme-edit", Slot::Selection);
        walk("up.layer.scheme-edit", Slot::Background);
        walk("up.layer.scheme-edit", Slot::Color(15));
        walk("left.layer.scheme-edit", Slot::Color(7));
        act(&mut tab, &shared, "esc.layer");
        assert_eq!(tab.node(), "looks-resources", "{machine}");
    }
}

#[test]
fn a_color_picked_from_its_list_is_one_change_that_undo_takes_back() {
    for (machine, build) in machines() {
        let mut shared = build();
        let count = shared.document().count();
        let (mut tab, name) = on_own(&shared);
        let before = colors(&shared, &name);
        act(&mut tab, &shared, "down.layer.scheme-edit");
        act(&mut tab, &shared, "enter.layer.scheme-edit");
        assert_eq!(tab.node(), "looks.scheme-edit.list", "{machine}");
        assert!(drawn(&tab, &shared).contains("Type a color as #rrggbb"));
        // the list opens on red itself; eight down is bright red
        for _ in 0..8 {
            assert!(act(&mut tab, &shared, "down.layer.list").is_empty());
        }
        let made = act(&mut tab, &shared, "enter.layer.list");
        let bright_red = before.color(9);
        assert_eq!(
            one_change(&made).name,
            format!("set {name}'s red color to {}", hex(bright_red))
        );
        assert_eq!(tab.node(), "looks.scheme-edit", "{machine}");
        apply(&mut shared, &made);
        assert_eq!(colors(&shared, &name).color(1), bright_red, "{machine}");
        let text = kept(&shared, &name);
        assert!(
            text.contains(&format!("palette = 1={}\n", hex(bright_red))),
            "{text}"
        );
        assert!(
            text.starts_with(&format!("# {name}: a scheme of the fixture\n")),
            "the comment at the head stays: {text}"
        );
        assert_eq!(
            shared.document().review().schemes,
            [(name.clone(), FritEdit::Replace)],
            "{machine}"
        );
        assert_eq!(shared.document().count(), count + 1, "{machine}");
        assert!(drawn(&tab, &shared).contains(words::CHANGED_NOT_SAVED));
        shared.undo();
        assert_eq!(colors(&shared, &name), before, "{machine}: undo");
        assert_eq!(shared.document().count(), count, "{machine}: undo");
    }
}

#[test]
fn a_typed_color_is_one_change_and_a_text_that_is_no_color_stays_typed() {
    for (machine, build) in machines() {
        let mut shared = build();
        let (mut tab, name) = on_own(&shared);
        act(&mut tab, &shared, "right.layer.scheme-edit");
        let made = act(&mut tab, &shared, "hash.layer.scheme-edit");
        assert!(
            said(&made)
                .iter()
                .any(|l| l.contains(&schemes::words::name(8)) && l.contains("[Enter]")),
            "{made:?}"
        );
        assert_eq!(tab.node(), "looks.scheme-edit.typing", "{machine}");
        type_in(&mut tab, &shared, "char.typing", "12zz56");
        assert!(drawn(&tab, &shared).contains("#12zz56"));
        let made = act(&mut tab, &shared, "enter.typing");
        assert!(
            said(&made).iter().any(|l| l.contains("is not a color")),
            "{made:?}"
        );
        assert!(
            !made
                .iter()
                .any(|c| matches!(c, Command::Change(UiChange::Document(_))))
        );
        assert_eq!(tab.node(), "looks.scheme-edit.typing", "{machine}");
        for _ in 0..6 {
            act(&mut tab, &shared, "backspace.typing");
        }
        type_in(&mut tab, &shared, "char.typing", "1E90FF");
        let made = act(&mut tab, &shared, "enter.typing");
        assert_eq!(
            one_change(&made).name,
            format!("set {name}'s bright black color to #1e90ff")
        );
        assert_eq!(tab.node(), "looks.scheme-edit", "{machine}");
        apply(&mut shared, &made);
        assert_eq!(
            colors(&shared, &name).color(8),
            Rgb::new(0x1e, 0x90, 0xff),
            "{machine}"
        );
        // Esc drops a typed color, and nothing changes
        act(&mut tab, &shared, "hash.layer.scheme-edit");
        type_in(&mut tab, &shared, "char.typing", "000000");
        assert!(act(&mut tab, &shared, "esc.typing").is_empty());
        assert_eq!(tab.node(), "looks.scheme-edit", "{machine}");
        assert_eq!(colors(&shared, &name).color(8), Rgb::new(0x1e, 0x90, 0xff));
    }
}

#[test]
fn the_cursor_and_the_selection_can_be_set_and_unset() {
    for (machine, build) in machines() {
        let mut shared = build();
        let (mut tab, name) = on_own(&shared);
        for _ in 0..9 {
            act(&mut tab, &shared, "down.layer.scheme-edit");
        }
        assert_eq!(slot(&tab), Slot::Cursor);
        assert!(colors(&shared, &name).cursor().is_none(), "{machine}");
        assert!(drawn(&tab, &shared).contains("No cursor color is set"));
        // the list opens on Not set, its last choice; bright white is above
        act(&mut tab, &shared, "enter.layer.scheme-edit");
        act(&mut tab, &shared, "up.layer.list");
        let made = act(&mut tab, &shared, "enter.layer.list");
        let white = colors(&shared, &name).color(15);
        assert_eq!(
            one_change(&made).name,
            format!("set {name}'s cursor color to {}", hex(white))
        );
        apply(&mut shared, &made);
        assert_eq!(colors(&shared, &name).cursor(), Some(white));
        assert!(kept(&shared, &name).contains(&format!("cursor-color = {}\n", hex(white))));
        act(&mut tab, &shared, "enter.layer.scheme-edit");
        act(&mut tab, &shared, "end.layer.list");
        let made = act(&mut tab, &shared, "enter.layer.list");
        assert_eq!(
            one_change(&made).name,
            format!("unset {name}'s cursor color")
        );
        apply(&mut shared, &made);
        assert!(colors(&shared, &name).cursor().is_none(), "{machine}");
        assert!(!kept(&shared, &name).contains("cursor-color"));
        // the selection too, by its typed value
        act(&mut tab, &shared, "right.layer.scheme-edit");
        act(&mut tab, &shared, "hash.layer.scheme-edit");
        type_in(&mut tab, &shared, "char.typing", "334455");
        let made = act(&mut tab, &shared, "enter.typing");
        apply(&mut shared, &made);
        assert!(
            kept(&shared, &name).contains("selection-background = #334455\n"),
            "{machine}"
        );
        // the foreground cannot be left unset: its list has no Not set
        let p = colors(&shared, &name);
        let fg = editor::Picks::of(Slot::Foreground, &p);
        assert!(!fg.picks.contains(&editor::Pick::Unset));
        let cursor = editor::Picks::of(Slot::Cursor, &p);
        assert_eq!(cursor.picks.last(), Some(&editor::Pick::Unset));
    }
}

#[test]
fn a_color_set_to_the_value_it_has_changes_nothing() {
    for (machine, build) in machines() {
        let shared = build();
        let (mut tab, _) = on_own(&shared);
        act(&mut tab, &shared, "enter.layer.scheme-edit");
        let made = act(&mut tab, &shared, "enter.layer.list");
        assert!(made.is_empty(), "{machine}: {made:?}");
        assert_eq!(tab.node(), "looks.scheme-edit", "{machine}");
    }
}

#[test]
fn a_shipped_scheme_s_copy_is_what_the_editor_changes() {
    for (machine, build) in machines() {
        let mut shared = build();
        let mut tab = Looks::new(true);
        screen(&tab, &shared, 100, 30, true);
        go_to(
            &mut tab,
            &shared,
            |i| matches!(i, Item::Scheme(s) if schemes::kind(&shared, s) == Kind::Shipped),
        );
        let Some(Item::Scheme(s)) = tab.highlighted(&shared) else {
            panic!("{machine}: no shipped scheme");
        };
        let from = schemes::name(&shared, &s);
        let shipped = schemes::colors(&shared, &s);
        act(&mut tab, &shared, "e.view.resources");
        let made = act(&mut tab, &shared, "enter.typing");
        apply(&mut shared, &made);
        let copy = format!("{from}-copy");
        assert_eq!(tab.node(), "looks.scheme-edit", "{machine}");
        act(&mut tab, &shared, "hash.layer.scheme-edit");
        type_in(&mut tab, &shared, "char.typing", "010203");
        let made = act(&mut tab, &shared, "enter.typing");
        assert_eq!(
            one_change(&made).name,
            format!("set {copy}'s black color to #010203")
        );
        apply(&mut shared, &made);
        assert_eq!(colors(&shared, &copy).color(0), Rgb::new(1, 2, 3));
        let kept = &shared.document().content().schemes.kept;
        assert!(kept.contains_key(&copy) && !kept.contains_key(&from));
        assert_eq!(schemes::colors(&shared, &s), shipped, "{machine}");
    }
}

#[test]
fn a_scheme_that_does_not_read_opens_no_list_and_says_why() {
    let mut ran = 0;
    for (machine, build) in machines() {
        let shared = build();
        if schemes::by_name(&shared, "broken").is_none() {
            continue;
        }
        let (mut tab, _) = editing(&shared, |n| n == "broken");
        assert!(
            drawn(&tab, &shared).contains("It does not read"),
            "{machine}"
        );
        assert!(act(&mut tab, &shared, "enter.layer.scheme-edit").is_empty());
        assert!(act(&mut tab, &shared, "hash.layer.scheme-edit").is_empty());
        assert_eq!(tab.node(), "looks.scheme-edit", "{machine}");
        ran += 1;
    }
    assert!(ran > 0, "no machine has the scheme broken");
}

#[test]
fn e_on_a_scheme_removed_at_the_next_save_says_why_it_does_not_open() {
    for (machine, build) in machines() {
        let mut shared = build();
        let (mut tab, name) = on_own(&shared);
        act(&mut tab, &shared, "esc.layer");
        let at = go_to(
            &mut tab,
            &shared,
            |i| matches!(i, Item::Scheme(s) if schemes::name(&shared, s) == name),
        );
        let made = tab.update(
            &shared,
            vtium_config_core::ui::Action::item("r.view.resources", at),
        );
        apply(&mut shared, &made);
        assert!(schemes::removed(&shared, &name), "{machine}");
        let made = act(&mut tab, &shared, "e.view.resources");
        assert!(
            said(&made).iter().any(|l| l.contains("cannot be edited")),
            "{machine}: {made:?}"
        );
        assert_eq!(tab.node(), "looks-resources", "{machine}");
    }
}

/// The color of the swatch on the first row of `buf` that holds `label`,
/// the first `██` after the label.
fn swatch_on(
    buf: &ratatui_core::buffer::Buffer,
    label: &str,
) -> Option<ratatui_core::style::Color> {
    let rows = rows_of(buf);
    let (y, row) = rows.iter().enumerate().find(|(_, r)| r.contains(label))?;
    let from = row.find(label)?;
    let at = row.get(from..)?.find('█')?.saturating_add(from);
    let x = row.get(..at)?.chars().count();
    let cell = buf.cell((u16::try_from(x).ok()?, u16::try_from(y).ok()?))?;
    Some(cell.style().fg.unwrap_or(ratatui_core::style::Color::Reset))
}

#[test]
fn each_swatch_shows_its_color_in_the_grid_and_in_the_list() {
    use ratatui_core::style::Color;
    for (machine, build) in machines() {
        let shared = build();
        let (mut tab, name) = on_own(&shared);
        let p = colors(&shared, &name);
        let rgb = |c: Rgb| Some(Color::Rgb(c.r, c.g, c.b));
        for (w, h) in SIZES {
            let buf = screen(&tab, &shared, w, h, true);
            assert_eq!(
                swatch_on(&buf, " 1 red"),
                rgb(p.color(1)),
                "{machine} {w}×{h}"
            );
            assert_eq!(
                swatch_on(&buf, "Background"),
                rgb(p.bg()),
                "{machine} {w}×{h}"
            );
        }
        act(&mut tab, &shared, "enter.layer.scheme-edit");
        for (w, h) in SIZES {
            let buf = screen(&tab, &shared, w, h, true);
            assert_eq!(
                swatch_on(&buf, "│ ○ ██  9 bright red"),
                rgb(p.color(9)),
                "{machine} {w}×{h}"
            );
        }
    }
}

#[test]
fn f1_gives_every_color_in_words() {
    for (machine, build) in machines() {
        let shared = build();
        let (tab, name) = on_own(&shared);
        let text = tab.full_text(&shared).unwrap_or_default();
        let p = colors(&shared, &name);
        for n in 0u8..16 {
            assert!(text.contains(&hex(p.color(n))), "{machine}: {n}\n{text}");
        }
        for word in [
            "Foreground",
            "Background",
            "Cursor",
            "Selection",
            &schemes::words::name(15),
        ] {
            assert!(text.contains(word), "{machine}: {word}\n{text}");
        }
    }
}

#[test]
fn a_typed_color_reads_as_hash_and_six_hex_digits() {
    assert_eq!(
        editor::typed_color("#1e90ff"),
        Some(Rgb::new(0x1e, 0x90, 0xff))
    );
    assert_eq!(
        editor::typed_color(" 1E90FF "),
        Some(Rgb::new(0x1e, 0x90, 0xff))
    );
    for bad in [
        "",
        "#",
        "#1e90f",
        "#1e90ff0",
        "#1e90fg",
        "red",
        "##1e90ff",
        "#１e90ff",
    ] {
        assert_eq!(editor::typed_color(bad), None, "{bad:?}");
    }
}

/// `#rrggbb`.
fn hex(c: Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", c.r, c.g, c.b)
}
