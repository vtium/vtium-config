//! The Effects tab's screens, each drawn at 100×30 and 80×25 on the
//! screen map's machine and on the large machine: the list on its filter
//! line, a vtlook's chain beside the list, a color map's facts, a shader's
//! facts, a planned filter's facts, the list of groups in the list box, a
//! vtlook's detail, a vtlook that does not read, a color map's detail, a
//! filter's detail, the search, and an animated vtlook beside the list
//! and in its detail and an animated shader's facts, on each machine with
//! the fixtures' animated vtlooks and shaders added. Every screen is checked for rows of the terminal's width,
//! for what it must still show at 80×25, and for the same text without
//! color, where the highlight stays in reverse video and each mark is a
//! word.
//!
//! Each screen's text is kept under `tests/snapshots/`, with a grid of
//! the attributes that show where no color does. A test fails when a
//! drawn screen differs from its snapshot, and
//! `VTIUM_CONFIG_BLESS=1 cargo test -p vtium-config-tab-effects --test screens`
//! writes the snapshots again.
//!
//! References:
//! - ADR-1403 D11, "The tabs' layouts", the Effects bullet, and the
//!   catalog's Effects screens.
//! - ADR-1206 D10: 100×30, 80×25, `NO_COLOR` and a monochrome console,
//!   on the screen map's machine and a large one.
//! - ADR-1304 D3, its note of 2026-11-28: the planned filters show in the
//!   tab and do nothing until vtium builds them.
//! - ADR-1305 D8, its note of 2026-12-01: an animated look is marked, and
//!   its picture is its first frame.

mod common;

use common::{
    SIZES, Searching, act, check_rows, check_without_color, machines, repeat, rows_of, screen,
    screen_searching, snapshot, snapshot_text,
};
use vtium_config_core::found::effects::{Built, Dialect, Paths};
use vtium_config_core::ui::Shared;
use vtium_config_tab_effects::{Effects, words};
use vtium_config_widgets::tab::Tab;

/// Highlights the first item whose name is `name`, with Down from the
/// filter line, drawing first so the moves act on a drawn screen.
/// Highlights the filter `name`, whose name a vtlook may share, after
/// drawing the screen.
fn highlight_filter(tab: &mut Effects, shared: &Shared, name: &str, w: u16, h: u16) {
    screen(tab, shared, w, h, true);
    let at = tab
        .find_items(shared)
        .iter()
        .position(|i| {
            i.name == name
                && i.description
                    .as_deref()
                    .is_some_and(|d| d.contains("filter"))
        })
        .unwrap_or_else(|| panic!("no filter {name}"));
    repeat(tab, shared, "down.view", at + 1);
}

fn highlight(tab: &mut Effects, shared: &Shared, name: &str, w: u16, h: u16) {
    screen(tab, shared, w, h, true);
    let at = tab
        .find_items(shared)
        .iter()
        .position(|i| i.name == name)
        .unwrap_or_else(|| panic!("no item {name}"));
    repeat(tab, shared, "down.view", at + 1);
}

/// Draws the screen `set` leaves on each machine at each size, checks it,
/// and compares the screens without color with the snapshot `name`.
/// `must` gives, for each machine, what the screen shows at every size.
fn check_screen(
    name: &str,
    must: &[(&str, &[&str])],
    set: impl Fn(&mut Effects, &mut Shared, &str, u16, u16),
) {
    check_search_screen(name, must, |tab, shared, machine, w, h, _| {
        set(tab, shared, machine, w, h);
    });
}

/// Checks the screen `set` leaves as [`check_screen`] does, with the
/// search row of the shell's search that `set` opens.
fn check_search_screen(
    name: &str,
    must: &[(&str, &[&str])],
    set: impl Fn(&mut Effects, &mut Shared, &str, u16, u16, &mut Searching),
) {
    let mut text = String::new();
    for (machine, build) in machines() {
        for (w, h) in SIZES {
            let mut shared = build();
            let mut tab = Effects::new(true);
            let mut shell = Searching::default();
            set(&mut tab, &mut shared, machine, w, h, &mut shell);
            let with = screen_searching(&tab, &shared, w, h, true, shell.row(&tab));
            check_rows(&with, w, h);
            let mut mono = Effects::new(false);
            let mut mono_shared = build();
            let mut mono_shell = Searching::default();
            set(&mut mono, &mut mono_shared, machine, w, h, &mut mono_shell);
            let without = screen_searching(&mono, &mono_shared, w, h, false, mono_shell.row(&mono));
            check_without_color(&with, &without);
            let all = rows_of(&without).join("\n");
            for (m, strings) in must {
                if *m != machine && *m != "*" {
                    continue;
                }
                for s in *strings {
                    assert!(
                        all.contains(s),
                        "{name} on {machine} at {w}×{h} lacks {s:?}\n{all}"
                    );
                }
            }
            text.push_str(&format!("== {machine} {w}x{h} ==\n"));
            text.push_str(&snapshot_text(&without));
        }
    }
    snapshot(name, &text);
}

#[test]
fn the_list_opens_on_its_filter_line_with_its_groups() {
    check_screen(
        "effects-list",
        &[
            (
                "*",
                &[
                    "Show: All ▾",
                    words::VTLOOKS,
                    words::NO_FILTER,
                    vtium_config_core::batch::words::BUILT_IN,
                    "[Enter]",
                ],
            ),
            (
                "map",
                &[
                    words::COLOR_MAPS,
                    "sepia.cube",
                    words::ACTIVE,
                    words::NOT_ACTIVE,
                    "error",
                    "crt",
                    words::SAMPLE_PLAIN,
                ],
            ),
            ("large", &["of 274"]),
        ],
        |tab, shared, _, w, h| {
            screen(tab, shared, w, h, true);
        },
    );
}

#[test]
fn a_vtlook_s_chain_reads_left_to_right_beside_the_list() {
    check_screen(
        "effects-vtlook",
        &[
            ("*", &["tint", words::USED_BY]),
            (
                "map",
                &[
                    "frame → spatial: none → turn",
                    "amber · preset",
                    "color 255,176,0 · amount 1",
                    "amber, on the sample screen",
                ],
            ),
            (
                "large",
                &[
                    "look-004",
                    "scanlines (no shader file)",
                    "scanlines  no shader file",
                ],
            ),
        ],
        |tab, shared, machine, w, h| {
            let name = if machine == "map" {
                "amber"
            } else {
                "look-004"
            };
            highlight(tab, shared, name, w, h);
        },
    );
}

#[test]
fn a_color_map_s_facts_sit_beside_the_list() {
    check_screen(
        "effects-map",
        &[
            (
                "*",
                &[words::COLOR_MAP, words::FILE, words::STATE, words::USED_BY],
            ),
            (
                "map",
                &[
                    "Color map sepia.cube",
                    "● active · trusted",
                    "sepia.cube, on the sample screen",
                ],
            ),
            ("large", &["Color map map-00.cube"]),
        ],
        |tab, shared, machine, w, h| {
            let name = if machine == "map" {
                "sepia.cube"
            } else {
                "map-00.cube"
            };
            highlight(tab, shared, name, w, h);
        },
    );
}

#[test]
fn the_filter_line_opens_the_groups_in_the_list_box() {
    check_screen(
        "effects-groups",
        &[("*", &words::GROUP_CHOICES)],
        |tab, shared, _, w, h| {
            screen(tab, shared, w, h, true);
            act(tab, shared, "enter.view.effects");
            assert_eq!(tab.node(), "effects.filter");
        },
    );
}

#[test]
fn a_vtlook_s_detail_lists_its_layers_and_the_filters_with_no_shader_file() {
    check_screen(
        "effects-detail-vtlook",
        &[
            (
                "*",
                &[
                    "vtlook",
                    "File",
                    words::COLOR_LAYER,
                    words::D_REQUIRES,
                    words::REQUIRES_NOT_SHOWN,
                ],
            ),
            (
                "map",
                &[
                    "vtlook amber",
                    "/usr/share/vtium/looks/amber.vtlook",
                    words::READS,
                    words::SPATIAL_LAYER_NONE,
                    "To change a preset",
                ],
            ),
            (
                "large",
                &[
                    "vtlook look-004",
                    words::SPATIAL_LAYER,
                    "scanlines  no shader file",
                ],
            ),
        ],
        |tab, shared, machine, w, h| {
            let name = if machine == "map" {
                "amber"
            } else {
                "look-004"
            };
            highlight(tab, shared, name, w, h);
            act(tab, shared, "enter.view.effects");
            assert_eq!(tab.node(), "effects.effect");
        },
    );
}

#[test]
fn a_vtlook_that_does_not_read_gives_its_error_whole() {
    check_screen(
        "effects-detail-error",
        &[
            (
                "*",
                &[words::DOES_NOT_READ, "draws the built-in vtlook instead"],
            ),
            (
                "map",
                &[
                    "vtlook green",
                    "administrator's",
                    words::HIDES,
                    "glow, expected",
                    "cube or levels",
                ],
            ),
            (
                "large",
                &["vtlook look-024", "found bloom", "curvature, glow"],
            ),
        ],
        |tab, shared, machine, w, h| {
            screen(tab, shared, w, h, true);
            let items = tab.find_items(shared);
            let at = if machine == "map" {
                items
                    .iter()
                    .position(|i| i.name == "green" && i.fact.contains("error"))
            } else {
                items.iter().position(|i| i.name == "look-024")
            };
            repeat(tab, shared, "down.view", at.unwrap_or(0) + 1);
            act(tab, shared, "enter.view.effects");
        },
    );
}

#[test]
fn a_color_map_s_detail_gives_its_state_and_its_trust() {
    check_screen(
        "effects-detail-map",
        &[
            ("*", &[words::COLOR_MAP, words::D_FILE, words::D_STATE]),
            (
                "map",
                &[
                    "Color map loose.cube",
                    words::FAILS_TRUST,
                    "belongs to user 1000",
                ],
            ),
            (
                "large",
                &["Color map map-01.cube", "○ not active · trusted"],
            ),
        ],
        |tab, shared, machine, w, h| {
            let name = if machine == "map" {
                "loose.cube"
            } else {
                "map-01.cube"
            };
            highlight(tab, shared, name, w, h);
            act(tab, shared, "enter.view.effects");
        },
    );
}

// A shader's facts beside the list give its dialect, its license and the
// paths it runs on: the package's scanlines on both paths, once active
// where it is not. A shader in Ghostty's dialect has no header, and vtium
// translates it for the GPU path.
#[test]
fn a_shader_s_facts_give_its_dialect_license_and_paths() {
    check_screen(
        "effects-shader",
        &[
            ("*", &[words::SHADER, words::DIALECT, words::RUNS]),
            (
                "map",
                &[
                    "Shader scanlines.vtshader",
                    words::dialect(Dialect::Vtium),
                    "MIT",
                    "on the CPU and GPU paths",
                ],
            ),
            (
                "large",
                &[
                    "Shader shader-03.glsl",
                    words::dialect(Dialect::Ghostty),
                    words::GHOSTTY_RUNS_INACTIVE,
                ],
            ),
        ],
        |tab, shared, machine, w, h| {
            let name = if machine == "map" {
                "scanlines.vtshader"
            } else {
                "shader-03.glsl"
            };
            highlight(tab, shared, name, w, h);
        },
    );
}

// A shader's detail shows its header: its line of help, its license, how
// many pixels it reads and each parameter with its default, kind and
// help. A shader that is not active runs once it is.
#[test]
fn a_shader_s_detail_shows_its_header_parameters_and_license() {
    check_screen(
        "effects-detail-shader",
        &[
            (
                "*",
                &[
                    words::D_HELP,
                    words::D_LICENSE,
                    words::D_PIXELS,
                    words::D_SETTINGS,
                ],
            ),
            (
                "map",
                &[
                    "Shader mask.vtshader",
                    "MIT",
                    "1 pixel for each pixel that the shader writes",
                    "kind       grille",
                    "grille, grille-lite, slot, shadow",
                    "on the CPU and GPU paths",
                ],
            ),
            (
                "large",
                &[
                    "Shader shader-00.vtshader",
                    "Passes the picture through.",
                    words::NO_PARAMS,
                    "on the GPU path, once active",
                ],
            ),
        ],
        |tab, shared, machine, w, h| {
            let name = if machine == "map" {
                "mask.vtshader"
            } else {
                "shader-00.vtshader"
            };
            highlight(tab, shared, name, w, h);
            act(tab, shared, "enter.view.effects");
            assert_eq!(tab.node(), "effects.effect");
        },
    );
}

// A filter's facts beside the list say, in one line at 80 columns, which
// paths draw it, with its settings and their defaults from its shader's
// header: the package's scanlines on both paths on the screen map's
// machine, and declared with no shader file on the large one, which has
// no scanlines shader.
#[test]
fn a_filter_s_facts_say_which_paths_draw_it() {
    check_screen(
        "effects-filter",
        &[
            ("*", &["Filters", "period     3"]),
            (
                "map",
                &[
                    "scanlines · spatial filter · CPU+GPU",
                    "Darkens the last row of every period rows",
                    words::does(Built::Drawn(Paths::BOTH)),
                    "in vtlooks crt",
                ],
            ),
            (
                "large",
                &[
                    "scanlines · spatial filter · no shader file",
                    words::does(Built::Declared),
                    "in vtlooks look-004",
                ],
            ),
        ],
        |tab, shared, _, w, h| {
            highlight_filter(tab, shared, "scanlines", w, h);
        },
    );
}

// crt has no shader file on either machine: it shows as declared, and
// its detail says vtium draws a vtlook without it and names no file.
#[test]
fn crt_is_declared_with_no_shader_file() {
    check_screen(
        "effects-detail-filter-crt",
        &[(
            "*",
            &[
                "Filter crt",
                "spatial filter · no shader file",
                words::does(Built::Declared),
                "pitch-x",
            ],
        )],
        |tab, shared, _, w, h| {
            highlight_filter(tab, shared, "crt", w, h);
            act(tab, shared, "enter.view.effects");
            assert_eq!(tab.node(), "effects.effect");
        },
    );
}

#[test]
fn a_filter_s_detail_gives_its_settings_and_the_vtlooks_that_name_it() {
    check_screen(
        "effects-detail-filter",
        &[
            (
                "*",
                &[
                    "Filter mask",
                    "spatial: runs before the turn",
                    words::D_SETTINGS,
                    "grille",
                    words::D_NAMED,
                ],
            ),
            ("map", &["/usr/share/vtium/shaders/mask.vtshader", "crt"]),
            ("large", &[words::D_NONE]),
        ],
        |tab, shared, _, w, h| {
            highlight(tab, shared, "mask", w, h);
            act(tab, shared, "enter.view.effects");
            assert_eq!(tab.node(), "effects.effect");
        },
    );
}

#[test]
fn the_search_keeps_the_items_whose_names_match() {
    check_search_screen(
        "effects-search",
        &[
            ("*", &["matching"]),
            ("map", &["matching *green", "green"]),
            ("large", &["matching ^admin", "admin-011"]),
        ],
        |tab, shared, machine, w, h, shell| {
            screen(tab, shared, w, h, true);
            shell.open(tab, shared);
            let typed = if machine == "map" {
                "*green"
            } else {
                "^admin-01"
            };
            shell.type_in(tab, shared, typed);
        },
    );
}

/// Adds the fixtures' two shaders that move, roll and trail, and the
/// vtlooks rolling and trails that hold them, to the machine of `shared`.
fn with_animated(shared: &mut Shared) {
    vtium_config_core::fixture::found::animated(&mut shared.found.effects);
}

// A vtlook that holds a shader that reads the time is marked animated in
// its row, on its shader's line in its chain, and in a line under its
// filters that says what it costs; its picture's title says the picture
// is its first frame. The vtlook that holds a shader that reads its
// previous frame is marked in its row too, and a still vtlook is not.
#[test]
fn an_animated_vtlook_is_marked_and_its_picture_is_its_first_frame() {
    check_screen(
        "effects-vtlook-animated",
        &[
            (
                "*",
                &[
                    "rolling    admin's, animated",
                    "roll       animated · speed 60",
                    "animated: redraws the screen at each refresh",
                    "rolling, first frame, on the sample screen",
                ],
            ),
            (
                "map",
                &["trails     admin's, animated", "amber      preset "],
            ),
        ],
        |tab, shared, _, w, h| {
            with_animated(shared);
            highlight(tab, shared, "rolling", w, h);
        },
    );
}

// An animated vtlook's detail says which filters move it, what that
// costs, and that the picture beside the list is its first frame.
#[test]
fn an_animated_vtlook_s_detail_says_what_moves_it() {
    check_screen(
        "effects-detail-vtlook-animated",
        &[(
            "*",
            &[
                "vtlook rolling",
                words::D_MOTION,
                "animated by roll",
                "1  roll       animated · speed 60",
            ],
        )],
        |tab, shared, _, w, h| {
            with_animated(shared);
            highlight(tab, shared, "rolling", w, h);
            act(tab, shared, "enter.view.effects");
            assert_eq!(tab.node(), "effects.effect");
        },
    );
}

// A shader that reads its previous frame is marked animated in its row,
// and its facts beside the list say what it reads and what it costs.
#[test]
fn an_animated_shader_s_facts_say_what_it_reads() {
    check_screen(
        "effects-shader-animated",
        &[(
            "*",
            &[
                "Shader trail.vtshader",
                "motion   reads its previous frame",
                "animated: redraws the screen at",
            ],
        )],
        |tab, shared, _, w, h| {
            with_animated(shared);
            highlight(tab, shared, "trail.vtshader", w, h);
        },
    );
}

/// A filter's settings that do not fit beside its name go on under the
/// settings, never under the name; and the line under the picture, here
/// the one for a terminal that cannot display images, ends with its last
/// word at 80 columns as at 100.
///
/// References:
/// - The UI spec's every-screen.md, rules 15 and 16: a text wraps inside
///   its column, and a message never ends in an ellipsis.
#[test]
fn a_filter_s_settings_and_the_picture_s_line_wrap_inside_their_columns() {
    let caption = vtium_config_core::preview::words::EFFECT_NO_PICTURES;
    for (w, h) in SIZES {
        let mut shared = vtium_config_core::fixture::padnoir::shared();
        shared.pictures.line = Some(vtium_config_core::ui::Message {
            line: caption.to_owned(),
            more: None,
        });
        let mut tab = Effects::new(false);
        highlight(&mut tab, &shared, "amber", w, h);
        let rows = rows_of(&screen(&tab, &shared, w, h, false));
        let all = rows.join("\n");
        // the column, in cells, where `text` starts in `row`
        let column = |row: &str, text: &str| row.find(text).map(|b| row[..b].chars().count());
        // the settings' column starts where tint's settings start
        let (at, tint) = rows
            .iter()
            .enumerate()
            .find_map(|(y, r)| column(r, "tint       color").map(|x| (y, x)))
            .unwrap_or_else(|| panic!("no tint at {w}×{h}\n{all}"));
        if !rows[at].contains("floor 0") {
            let next = rows.get(at + 1).map_or("", String::as_str);
            assert_eq!(
                column(next, "floor 0"),
                Some(tint + "tint       ".len()),
                "tint's settings at {w}×{h} wrap under the name\n{all}"
            );
        }
        // the rows under the picture's frame hold the line whole
        let bottom = rows
            .iter()
            .position(|r| r.contains('└'))
            .unwrap_or_else(|| panic!("no picture at {w}×{h}\n{all}"));
        let under: Vec<&str> = rows
            .iter()
            .skip(bottom + 1)
            .map(|r| r.split_once('│').map_or("", |(_, c)| c.trim()))
            .take_while(|r| !r.is_empty())
            .collect();
        assert_eq!(under.join(" "), caption, "at {w}×{h}\n{all}");
    }
}
