//! The Looks tab's screens, each drawn at 100×30 and 80×25 on the screen
//! map's machine and on the large machine: the list on a look, with the
//! console's own preview, filtered by the search, on a font set, a color
//! scheme and a pointer theme; a look's card, each of its lines' list
//! boxes, and what the look still misses; and the three details. Every
//! screen is checked for rows of the terminal's width, for what it must
//! still show at 80×25, and for the same text without color, where the
//! highlight stays in reverse video and each mark is a word.
//!
//! Each screen's text is kept under `tests/snapshots/`, with a grid of
//! the attributes that show where no color does. A test fails when a
//! drawn screen differs from its snapshot, and
//! `VTIUM_CONFIG_BLESS=1 cargo test -p vtium-config-tab-looks --test screens`
//! writes the snapshots again.
//!
//! References:
//! - ADR-1403 D11, "The tabs' layouts", the Looks bullet, and the catalog's Looks screens.
//! - ADR-1206 D10: 100×30, 80×25, `NO_COLOR` and a monochrome console, on the screen map's machine and a large one.

mod common;

use common::{
    SIZES, act, check_rows, check_without_color, go_to, machines, open_search, rows_of, screen,
    screen_searching, search_type, snapshot, snapshot_text,
};
use vtium_config_core::ui::{Live, Shared};
use vtium_config_tab_looks::Looks;
use vtium_config_tab_looks::card::Line;
use vtium_config_tab_looks::list::{Item, Scheme};
use vtium_config_tab_looks::words;
use vtium_config_widgets::search::Search;

/// Draws `name`'s screen four times, sets it up with `set`, checks each,
/// and compares the four with the snapshot `name`. `must` lists what the
/// screen still shows at 80×25, and `lit` whether it has a highlight.
fn check_screen(
    name: &str,
    must: &[&str],
    lit: bool,
    set: impl Fn(&mut Looks, &mut Shared, u16, u16),
) {
    check_searching(name, must, lit, |tab, shared, w, h| {
        set(tab, shared, w, h);
        None
    });
}

/// Checks `name`'s screen as [`check_screen`] does, where `set` also
/// gives the shell's `?` search it leaves open, whose row the screen
/// draws.
fn check_searching(
    name: &str,
    must: &[&str],
    lit: bool,
    set: impl Fn(&mut Looks, &mut Shared, u16, u16) -> Option<Search>,
) {
    let mut text = String::new();
    for (machine, build) in machines() {
        for (w, h) in SIZES {
            let mut shared = build();
            let mut tab = Looks::new(true);
            screen(&tab, &shared, w, h, true);
            let search = set(&mut tab, &mut shared, w, h);
            let with = screen_searching(&tab, &shared, search.as_ref(), w, h, true);
            check_rows(&with, w, h);
            let mut mono_shared = build();
            let mut mono = Looks::new(false);
            screen(&mono, &mono_shared, w, h, false);
            let search = set(&mut mono, &mut mono_shared, w, h);
            let without = screen_searching(&mono, &mono_shared, search.as_ref(), w, h, false);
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

/// The first look of the machine.
fn a_look(i: &Item) -> bool {
    matches!(i, Item::Look(n) if vtium_config_tab_looks::list::builtin(n).is_none())
}

/// Opens the first look's card and highlights its line `line`.
fn card_on(tab: &mut Looks, shared: &Shared, line: usize) {
    go_to(tab, shared, a_look);
    act(tab, shared, "enter.view.looks");
    for _ in 0..line {
        act(tab, shared, "down.layer.look");
    }
}

#[test]
fn the_list_shows_the_look_s_card_beside_it() {
    check_screen(
        "looks-list",
        &["Looks", words::LINE_FONT, "Size", words::SAMPLE_TITLE],
        true,
        |tab, shared, _, _| {
            go_to(tab, shared, a_look);
        },
    );
}

#[test]
fn in_a_vtium_console_the_preview_is_the_console_s_own_text() {
    check_screen(
        "looks-list-console",
        &[
            words::SAMPLE_TITLE,
            vtium_config_core::preview::words::SAMPLE_BOLD,
        ],
        true,
        |tab, shared, _, _| {
            shared.console.live = Live::On;
            go_to(tab, shared, a_look);
        },
    );
}

/// In a vtium console that shows pictures, the preview's box is the
/// place of the picture drawn with the look, titled for the look, with
/// none of the console's own text in it. The large machine's look names a
/// font set that is not installed, which the font helper cannot draw, so
/// its box keeps the console's own text.
///
/// References:
/// - ADR-1403 D11, "The tabs' layouts", the Looks bullet's note of 2026-12-02: the preview is a picture drawn with the look.
#[test]
fn where_pictures_show_the_preview_is_the_place_of_the_look_s_picture() {
    check_screen("looks-list-picture", &[], true, |tab, shared, _, _| {
        shared.console.live = Live::On;
        shared.console.graphics = true;
        go_to(tab, shared, a_look);
    });
}

#[test]
fn the_search_filters_the_list_by_name() {
    check_searching(
        "looks-search",
        &["Color schemes", "solarized"],
        true,
        |tab, shared, _, _| {
            let mut search = Some(open_search(tab));
            search_type(tab, shared, &mut search, "^sol");
            search
        },
    );
}

#[test]
fn a_font_set_s_facts_sit_beside_the_list() {
    check_screen(
        "looks-font-set",
        &[words::LINE_FONT_SET, words::FONTS_BY_ROLE],
        true,
        |tab, shared, _, _| {
            go_to(tab, shared, |i| matches!(i, Item::FontSet(_)));
        },
    );
}

#[test]
fn a_color_scheme_s_facts_and_colors_sit_beside_the_list() {
    check_screen(
        "looks-schemes",
        &[
            words::LINE_PALETTE,
            vtium_config_core::batch::words::ALWAYS_ACTIVE,
            "todo.txt",
            "75%",
            "#",
        ],
        true,
        |tab, shared, _, _| {
            go_to(tab, shared, |i| {
                matches!(i, Item::Scheme(Scheme::BuiltIn("vga")))
            });
        },
    );
}

#[test]
fn a_pointer_theme_s_facts_sit_beside_the_list() {
    check_screen(
        "looks-pointers",
        &[words::LINE_POINTER, "State"],
        true,
        |tab, shared, _, _| {
            go_to(tab, shared, |i| matches!(i, Item::Pointer(_)));
        },
    );
}

#[test]
fn a_look_s_card_shows_the_set_and_its_text_font() {
    check_screen(
        "looks-card",
        &[
            "Name",
            words::LINE_FONT_SET,
            words::LINE_FONT,
            words::MORE_DETAILS,
        ],
        true,
        |tab, shared, _, _| {
            card_on(tab, shared, 0);
            common::card_line(tab, shared, Line::FontSet);
        },
    );
}

/// A built-in look beside the list and on its own card: marked built in,
/// its font line naming the fonts vtium compiles in for it, and behind
/// More details its smallest cell line the cell its first font needs.
///
/// References:
/// - ADR-1204 D16: the built-in looks listed first, each marked built in.
#[test]
fn a_built_in_look_shows_the_fonts_vtium_compiles_in() {
    check_screen(
        "looks-builtin",
        &[words::BUILT_IN, words::LINE_FONT],
        true,
        |tab, shared, _, _| {
            go_to(tab, shared, |i| *i == Item::Look("default".to_owned()));
        },
    );
    check_screen(
        "looks-builtin-card",
        &[words::LINE_MIN_CELL, "8x16"],
        true,
        |tab, shared, _, _| {
            go_to(tab, shared, |i| *i == Item::Look("default".to_owned()));
            act(tab, shared, "enter.view.looks");
            common::card_line(tab, shared, Line::MinCell);
        },
    );
}

#[test]
fn each_line_of_the_card_opens_its_list_box() {
    for (name, line, row, must) in [
        (
            "looks-card-font-set",
            Line::FontSet,
            "list.font-sets",
            "proof",
        ),
        (
            "looks-card-size",
            Line::Size,
            "list.font-sizes",
            "automatic",
        ),
        ("looks-card-scheme", Line::Palette, "list.palettes", "vga"),
        (
            "looks-card-vtlook",
            Line::Vtlook,
            "list.look-effects",
            words::NO_FILTER,
        ),
        (
            "looks-card-pointer",
            Line::Pointer,
            "list.pointer-themes",
            words::POINTER_OWN,
        ),
    ] {
        check_screen(name, &[must, "┌"], true, |tab, shared, _, _| {
            card_on(tab, shared, 0);
            common::card_line(tab, shared, line);
            act(tab, shared, row);
        });
    }
}

#[test]
fn what_a_look_still_misses_opens_behind_enter() {
    check_screen(
        "looks-missing",
        &["What the look still misses"],
        false,
        |tab, shared, _, _| {
            card_on(tab, shared, 0);
            common::card_roles(tab, shared);
            act(tab, shared, "enter.layer.look");
        },
    );
}

#[test]
fn the_details_of_a_font_set_a_scheme_and_a_pointer_theme() {
    for (name, must, pick) in [
        (
            "looks-font-set-detail",
            words::FONTS_BY_ROLE,
            (|i: &Item| matches!(i, Item::FontSet(_))) as fn(&Item) -> bool,
        ),
        ("looks-scheme-detail", words::COLORS_HEADING, |i: &Item| {
            matches!(i, Item::Scheme(Scheme::File(_)))
        }),
        ("looks-pointer-detail", words::USED_BY, |i: &Item| {
            matches!(i, Item::Pointer(_))
        }),
    ] {
        check_screen(name, &[must], false, |tab, shared, _, _| {
            go_to(tab, shared, pick);
            act(tab, shared, "enter.view.looks");
        });
    }
}

/// A built-in source has no file for the activation check to visit.
#[test]
fn a_set_in_use_with_no_external_files_is_not_an_unused_set() {
    use vtium_config_core::document::{Change, Edit, FontSetEdit};
    let mut shared = vtium_config_core::fixture::padnoir::shared();
    let edit = Edit::FontSet {
        frit: "proof".to_owned(),
        edit: FontSetEdit::Keep("source=builtin:unscii-8\n".to_owned()),
    };
    shared.change(Change::new("builtin only", edit)).unwrap();
    let item = Item::FontSet("proof".to_owned());
    let detail = vtium_config_tab_looks::resources::detail(&shared, &item, shared.fonts.used())
        .unwrap()
        .text();
    assert!(
        detail.contains("big") && detail.contains(words::READS) && detail.contains("unscii-8"),
        "{detail}"
    );
    assert!(!detail.contains(words::NOT_CHECKED), "{detail}");
}

#[test]
fn an_unused_font_set_shows_styles_explicit_roles_and_roles_from_faces() {
    use vtium_config_core::document::{Change, Edit, FontSetEdit};
    use vtium_config_core::fontset::{
        SetRole,
        roles::{Place, Style},
    };

    let mut shared = vtium_config_core::fixture::padnoir::shared();
    let text = "source=font:Regular\nsource=font:Heavy\nstyle=bold\nlayer=other\nsource=font:Icons # role=symbols\nsource=font:Noto Color Emoji\n";
    let edit = Edit::FontSet {
        frit: "unused".to_owned(),
        edit: FontSetEdit::Keep(text.to_owned()),
    };
    shared.change(Change::new("unused set", edit)).unwrap();
    let item = Item::FontSet("unused".to_owned());
    let detail = vtium_config_tab_looks::resources::detail(&shared, &item, shared.fonts.used())
        .unwrap()
        .text();
    assert!(detail.contains(words::NOT_CHECKED), "{detail}");
    for (place, font) in [
        (Place::Role(SetRole::Text), "Regular"),
        (Place::Styled(Style::Bold), "Heavy"),
        (Place::Role(SetRole::Symbols), "Icons"),
        (Place::Role(SetRole::Emoji), "Noto Color Emoji"),
    ] {
        let role = words::role(place);
        assert!(
            detail.lines().any(|line| line
                .trim_start()
                .strip_prefix(role)
                .is_some_and(|rest| rest.trim() == font)),
            "{role} {font} missing from {detail}"
        );
    }
}

/// A font set's detail cuts a font's path before the column of marks, so
/// the mark stays in its column with a blank before it, and the path keeps
/// its file name. The font set proof, which the look big uses, names a
/// font file by a long path here.
#[test]
fn a_font_set_s_detail_cuts_a_long_path_before_the_mark() {
    use vtium_config_core::document::{Change, Edit, FontSetEdit};
    let path = "/usr/share/fonts/misc/a-folder-with-a-long-name/Tiny5Mono-Regular.bdf";
    let regular =
        vtium_config_core::fontset::words::role_name(vtium_config_core::fontset::SetRole::Text);
    for (_, build) in machines().into_iter().take(1) {
        for (w, h) in SIZES {
            let mut shared = build();
            let edit = Edit::FontSet {
                frit: "proof".to_owned(),
                edit: FontSetEdit::Keep(format!("source=bdf:{path}\n")),
            };
            assert!(shared.change(Change::new("a long path", edit)).is_ok());
            let mut tab = Looks::new(true);
            go_to(&mut tab, &shared, |i| {
                *i == Item::FontSet("proof".to_owned())
            });
            act(&mut tab, &shared, "enter.view.looks");
            let rows = rows_of(&screen(&tab, &shared, w, h, true));
            let row = rows
                .iter()
                .find(|r| {
                    r.trim_start().starts_with(regular) && r.contains("Tiny5Mono-Regular.bdf")
                })
                .unwrap_or_else(|| {
                    panic!("no row names the font at {w}×{h}:\n{}", rows.join("\n"))
                });
            let cells: Vec<char> = row.chars().collect();
            let role = row.find(regular).map(|b| row[..b].chars().count());
            let mark = cells.iter().position(|c| *c == '✗');
            assert_eq!(
                (role, mark.map(|m| m.saturating_sub(role.unwrap_or(0)))),
                (role, Some(14 + 34)),
                "{w}×{h}: {row}"
            );
            assert_eq!(
                cells.get(mark.unwrap_or(1) - 1),
                Some(&' '),
                "{w}×{h}: {row}"
            );
            assert!(row.contains('…'), "{w}×{h}: {row}");
        }
    }
}

/// At 80×25, a fact beside the list that is wider than its pane ends with
/// `…`, and F1 opens the whole of it. On the screen map's machine, the
/// built-in look default's font names the chain of fonts vtium compiles
/// in for it, which the pane cuts.
#[test]
fn a_fact_cut_at_80_columns_ends_with_an_ellipsis() {
    use vtium_config_widgets::tab::Tab;
    let shared = vtium_config_core::fixture::padnoir::shared();
    let mut tab = Looks::new(true);
    go_to(&mut tab, &shared, |i| {
        *i == Item::Look("default".to_owned())
    });
    let rows = rows_of(&screen(&tab, &shared, 80, 25, true));
    let row = rows
        .iter()
        .find(|r| {
            r.rsplit('│').next().is_some_and(|right| {
                right
                    .trim_start()
                    .starts_with(&format!("{} ", words::LINE_FONT))
            })
        })
        .unwrap_or_else(|| panic!("no font:\n{}", rows.join("\n")));
    let right = row.rsplit('│').next().unwrap_or_default().trim_end();
    assert!(right.ends_with('…'), "{right:?}");
    let f1 = tab.full_text(&shared).unwrap_or_default();
    assert!(f1.contains(", then "), "{f1}");
}

/// A font set's detail wraps what the set still misses, so the advice
/// after the reason shows whole at 80×25 as at 100×30, at the line's own
/// indent.
#[test]
fn a_font_set_s_detail_wraps_what_it_still_misses() {
    use vtium_config_core::document::{Change, Edit, FontSetEdit};
    use vtium_config_tab_looks::missing;
    for (w, h) in SIZES {
        let mut shared = vtium_config_core::fixture::padnoir::shared();
        let edit = Edit::FontSet {
            frit: "proof".to_owned(),
            edit: FontSetEdit::Keep("source=font:No Such Font Anywhere\n".to_owned()),
        };
        assert!(shared.change(Change::new("missing", edit)).is_ok());
        let mut tab = Looks::new(true);
        go_to(&mut tab, &shared, |i| {
            *i == Item::FontSet("proof".to_owned())
        });
        act(&mut tab, &shared, "enter.view.looks");
        let rows = rows_of(&screen(&tab, &shared, w, h, true));
        let at = rows
            .iter()
            .position(|r| r.contains(words::STILL_MISSES))
            .unwrap_or_else(|| panic!("{w}×{h}: no {}:\n{}", words::STILL_MISSES, rows.join("\n")));
        let shown = rows
            .iter()
            .skip(at + 1)
            .map(|r| r.trim())
            .collect::<Vec<_>>()
            .join(" ");
        for line in missing::misses_of(&missing::set_roles(shared.fonts.used(), "proof")) {
            let words = line.split_whitespace().collect::<Vec<_>>().join(" ");
            assert!(
                shown.contains(&words),
                "{w}×{h}: {words:?} in\n{}",
                rows.join("\n")
            );
        }
    }
}
