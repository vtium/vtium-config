//! `[f] Fix` on a look's card and a font set's detail: the fix each
//! answers through the `Tab` trait while it shows a problem with its
//! fonts, from vtium-config-core's fixes table, and the bar that offers
//! `[f] Fix` only then.
//!
//! References:
//! - ADR-1403 D11, "Problems and their fixes": a look's card and a font
//!   set's detail that show a problem offer `[f] Fix`, the problem's fix
//!   from the one table.

mod common;

use common::{act, apply, go_to, offered, screen};

use vtium_config_core::document::{Change, ConfEdit, Edit, FontSetEdit};
use vtium_config_core::fixes::{Fix, Kind};
use vtium_config_core::ui::Shared;
use vtium_config_tab_looks::Looks;
use vtium_config_tab_looks::list::Item;
use vtium_config_widgets::tab::Tab;

/// The screen map's machine, whose first look draws the font set `term`
/// made of `sources`; and that look's name.
fn machine(sources: &str) -> (Shared, String) {
    let mut shared = vtium_config_core::fixture::padnoir::shared();
    let look = common::own_look(&shared).name;
    let done = shared.change(Change::new(
        "term",
        Edit::All(vec![
            Edit::FontSet {
                frit: "term".to_owned(),
                edit: FontSetEdit::Keep(sources.to_owned()),
            },
            Edit::Conf(vec![ConfEdit::LookKey {
                name: look.clone(),
                key: "font-name",
                value: Some("term".to_owned()),
            }]),
        ]),
    ));
    assert!(done.is_ok(), "{done:?}");
    (shared, look)
}

/// The tab with the look `look`'s card open.
fn card(shared: &Shared, look: &str) -> Looks {
    let mut tab = Looks::new(true);
    screen(&tab, shared, 100, 30, true);
    go_to(&mut tab, shared, |i| i == &Item::Look(look.to_owned()));
    act(&mut tab, shared, "enter.view.looks");
    screen(&tab, shared, 100, 30, true);
    tab
}

/// The tab with the font set `set`'s detail open.
fn detail(shared: &Shared, set: &str) -> Looks {
    let mut tab = Looks::new(true);
    screen(&tab, shared, 100, 30, true);
    go_to(&mut tab, shared, |i| i == &Item::FontSet(set.to_owned()));
    act(&mut tab, shared, "enter.view.looks");
    screen(&tab, shared, 100, 30, true);
    tab
}

/// Whether the bar offers `[f] Fix` on the tab's screen.
fn offers(tab: &Looks, shared: &Shared, row: &str) -> bool {
    offered(tab, shared).iter().any(|r| r.id == row)
}

#[test]
fn a_card_whose_fonts_are_not_active_offers_the_look_s_activate_then_the_fix_of_what_is_left() {
    // Terminus is installed and trusted but not active; Noto Color Emoji
    // fails the trust rule
    let (mut shared, look) = machine("source=font:Terminus\nsource=font:Noto Color Emoji\n");
    let mut tab = card(&shared, &look);
    assert_eq!(tab.node(), "looks.look");
    assert_eq!(
        tab.fix(&shared),
        Some(Fix::with(Kind::LookFontsNotActive, &look))
    );
    assert!(offers(&tab, &shared, "f.layer.look"));
    // once the card's Activate has activated Terminus, the font that fails
    // the trust rule is what the card still shows
    assert!(offers(&tab, &shared, "shift-a.layer.look"));
    let made = act(&mut tab, &shared, "shift-a.layer.look");
    apply(&mut shared, &made);
    assert_eq!(
        tab.fix(&shared),
        Some(Fix::with(
            Kind::FontFailsTrust,
            "/usr/local/share/fonts/NotoColorEmoji.ttf"
        ))
    );
    // with nothing left that it can activate, the bar leaves Activate off
    assert!(!offers(&tab, &shared, "shift-a.layer.look"));
    // the list shows no card, and so offers no fix
    act(&mut tab, &shared, "esc.layer.look");
    assert_eq!(tab.node(), "looks");
    assert_eq!(tab.fix(&shared), None);
}

#[test]
fn a_card_whose_font_is_not_installed_goes_to_its_font_set() {
    let (shared, look) = machine("source=font:No Such Font Anywhere\n");
    let tab = card(&shared, &look);
    assert_eq!(tab.fix(&shared), Some(Fix::with(Kind::FontMissing, "term")));
    // a font that is not installed is nothing Activate can act on
    assert!(!offers(&tab, &shared, "shift-a.layer.look"));
}

#[test]
fn a_card_whose_look_draws_a_built_in_font_offers_no_fix() {
    let mut shared = vtium_config_core::fixture::padnoir::shared();
    let look = common::own_look(&shared).name;
    let done = shared.change(Change::new(
        "vtium-builtin",
        Edit::Conf(vec![ConfEdit::LookKey {
            name: look.clone(),
            key: "font-name",
            value: Some("vtium-builtin".to_owned()),
        }]),
    ));
    assert!(done.is_ok(), "{done:?}");
    let tab = card(&shared, &look);
    assert_eq!(tab.node(), "looks.look");
    assert_eq!(tab.fix(&shared), None);
    assert!(!offers(&tab, &shared, "f.layer.look"));
}

#[test]
fn a_font_set_s_detail_offers_activate_missing_then_the_fix_of_what_is_left() {
    let (mut shared, look) = machine("source=font:Terminus\nsource=font:Noto Color Emoji\n");
    let tab = detail(&shared, "term");
    assert_eq!(tab.node(), "looks.font-set");
    assert_eq!(tab.fix(&shared), Some(Fix::new(Kind::FontsNotActive)));
    assert!(offers(&tab, &shared, "f.layer.font-set"));
    let mut on_card = card(&shared, &look);
    let made = act(&mut on_card, &shared, "shift-a.layer.look");
    apply(&mut shared, &made);
    assert_eq!(
        tab.fix(&shared),
        Some(Fix::with(
            Kind::FontFailsTrust,
            "/usr/local/share/fonts/NotoColorEmoji.ttf"
        ))
    );
}
