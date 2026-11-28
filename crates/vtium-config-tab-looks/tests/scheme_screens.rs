//! The screens of a color scheme's forms on the Looks tab, each drawn at
//! 100×30 and 80×25 on the screen map's machine and on the large machine:
//! a new scheme's name being typed, a rename with the lines that follow
//! it, the editor's placeholder, and the list with a scheme the document
//! adds. Every screen is checked for rows of the terminal's width, for
//! what it must still show at 80×25, and for the same text without color,
//! where the highlight stays in reverse video.
//!
//! Each screen's text is kept under `tests/snapshots/`, with a grid of
//! the attributes that show where no color does, and
//! `VTIUM_CONFIG_BLESS=1 cargo test -p vtium-config-tab-looks --test scheme_screens`
//! writes the snapshots again.
//!
//! References:
//! - ADR-1403 D11, "The tabs' layouts", the Looks bullet's note on color schemes.
//! - ADR-1206 D10: 100×30, 80×25, `NO_COLOR` and a monochrome console, on the screen map's machine and a large one.

mod common;

use common::{
    SIZES, act, apply, check_rows, check_without_color, go_to, machines, rows_of, screen, snapshot,
    snapshot_text,
};
use vtium_config_core::document::{Change, ConfEdit, Edit};
use vtium_config_core::ui::Shared;
use vtium_config_tab_looks::Looks;
use vtium_config_tab_looks::list::{self, Item};
use vtium_config_tab_looks::schemes::{self, Kind};

/// Draws `name`'s screen four times, sets it up with `set`, checks each,
/// and compares the four with the snapshot `name`. `must` lists what the
/// screen still shows at 80×25, and `lit` whether it has a highlight.
fn check_screen(name: &str, must: &[&str], lit: bool, set: impl Fn(&mut Looks, &mut Shared)) {
    let mut text = String::new();
    for (machine, build) in machines() {
        for (w, h) in SIZES {
            let mut shared = build();
            let mut tab = Looks::new(true);
            screen(&tab, &shared, w, h, true);
            set(&mut tab, &mut shared);
            let with = screen(&tab, &shared, w, h, true);
            check_rows(&with, w, h);
            let mut mono_shared = build();
            let mut mono = Looks::new(false);
            screen(&mono, &mono_shared, w, h, false);
            set(&mut mono, &mut mono_shared);
            let without = screen(&mono, &mono_shared, w, h, false);
            check_without_color(&with, &without, lit);
            let all = rows_of(&with).join("\n");
            for m in must {
                assert!(
                    all.contains(m),
                    "{name} on {machine} at {w}×{h} lacks {m:?}\n{all}"
                );
            }
            text.push_str(&format!("== {machine} {w}x{h} ==\n"));
            text.push_str(&snapshot_text(&without));
        }
    }
    snapshot(name, &text);
}

/// Highlights the first scheme of `kind`.
fn to_scheme(tab: &mut Looks, shared: &Shared, kind: Kind) {
    go_to(
        tab,
        shared,
        |i| matches!(i, Item::Scheme(s) if schemes::kind(shared, s) == kind),
    );
}

#[test]
fn n_types_a_new_scheme_s_name() {
    check_screen(
        "looks-scheme-new",
        &["New color scheme", "new-scheme", "legacy", "[Enter] Keep"],
        true,
        |tab, shared| {
            to_scheme(tab, shared, Kind::BuiltIn);
            act(tab, shared, "n.view.resources");
        },
    );
}

#[test]
fn f2_types_a_scheme_s_new_name_and_names_what_follows_it() {
    check_screen(
        "looks-scheme-rename",
        &["Rename", "Name", "Follows it", "vtium.conf"],
        true,
        |tab, shared| {
            to_scheme(tab, shared, Kind::Own);
            let Some(Item::Scheme(s)) = tab.highlighted(shared) else {
                return;
            };
            let name = schemes::name(shared, &s);
            let done = shared.change(Change::new(
                "name it",
                Edit::Conf(vec![ConfEdit::Top {
                    key: "palette",
                    value: Some(name),
                }]),
            ));
            assert!(done.is_ok());
            act(tab, shared, "f2.view.resources");
        },
    );
}

#[test]
fn e_opens_the_editor_s_placeholder_with_the_scheme_s_colors() {
    check_screen(
        "looks-scheme-edit",
        &[
            "› Edit",
            "Planned",
            "The 16 colors",
            "15",
            "Background",
            "Selection",
        ],
        false,
        |tab, shared| {
            to_scheme(tab, shared, Kind::Own);
            act(tab, shared, "e.view.resources");
        },
    );
}

#[test]
fn a_scheme_the_document_adds_shows_in_the_list_before_save() {
    check_screen(
        "looks-scheme-added",
        &[
            "Color scheme new-scheme",
            "new, not saved",
            "new-scheme's colors",
        ],
        true,
        |tab, shared| {
            to_scheme(tab, shared, Kind::BuiltIn);
            act(tab, shared, "n.view.resources");
            let made = act(tab, shared, "enter.typing");
            apply(shared, &made);
            assert!(
                list::items(shared)
                    .iter()
                    .any(|i| matches!(i, Item::Scheme(list::Scheme::Added(_))))
            );
        },
    );
}
