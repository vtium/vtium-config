//! A size's specimen (ADR-1201 D4), drawn by the font helper the console
//! starts, `vtium-font-helper`, under its own sandbox, and laid out in
//! the TUI's process from the glyphs it answers with: no font is parsed in
//! the TUI's process.

#[path = "common/font_helper.rs"]
mod font_helper;

use std::path::{Path, PathBuf};
use std::sync::{Arc, mpsc};
use std::time::Duration;

use vtium_config::helper::steps::Tools;
use vtium_config::serve::FritText;
use vtium_config::specimen::{Helper, LINES, PICTURE_MAX, Picture, pixel_height};
use vtium_config_core::found::cache::CacheFile;
use vtium_config_tui::live::helper::{Back, Helped};

fn frit(text: &str) -> FritText {
    FritText {
        name: "t".to_owned(),
        text: text.to_owned(),
    }
}

fn helper() -> Helper {
    Helper::at(font_helper::program())
}

/// The TUI's font helper steps: the font sets in `frits` drawn by the real
/// font helper in a locale with no line of its own, and the color maps
/// read from `looks` under the trust rule of the user `euid`.
fn tools(frits: PathBuf, looks: PathBuf, euid: u32) -> Tools {
    Tools {
        frits,
        helper: helper(),
        locale: "C".to_owned(),
        looks,
        euid,
        fonts_cache: None,
        kept: Arc::default(),
    }
}

/// Runs one step of the TUI's font helper and returns its answer, which
/// it sends back from a thread of its own as it does to the TUI's loop.
/// The wait is bounded only so that a test fails instead of hanging.
fn answer(step: impl FnOnce(&Back)) -> Helped {
    let (sent, came) = mpsc::channel();
    let back = Back::new(Some(Arc::new(move || {
        let _ = sent.send(());
    })));
    step(&back);
    came.recv_timeout(Duration::from_secs(60))
        .expect("the step answers");
    let mut answers = back.take();
    assert_eq!(answers.len(), 1, "one answer: {answers:?}");
    answers.remove(0)
}

/// The picture the TUI's font helper paints for `shot`.
fn painted(tools: &Tools, shot: &vtium_config::specimen::Shot) -> Result<Picture, String> {
    match answer(|back| tools.picture(shot.clone(), back)) {
        Helped::Pictured(painted) => painted,
        other => panic!("a picture: {other:?}"),
    }
}

/// The specimen in a locale with no line of its own.
fn draw(helper: Helper, frit: &FritText, height: u32, max: (u32, u32)) -> Result<Picture, String> {
    vtium_config::specimen::draw(&helper, frit, height, max, "C")
}

/// The widest specimen line, in characters.
fn widest() -> u32 {
    LINES.iter().map(|l| l.chars().count()).max().unwrap_or(0) as u32
}

#[test]
fn a_bitmap_frit_draws_at_whole_multiples_of_its_cell() {
    if let Some(why) = vtium_testscript::qemu_without_seccomp() {
        eprintln!("skipped: {why}");
        return;
    }
    // unscii-8's cell is 8x8; 16 pixels draws it twice as large
    let p = draw(
        helper(),
        &frit("source=builtin:unscii-8\n"),
        16,
        PICTURE_MAX,
    )
    .expect("a picture");
    assert_eq!(
        (p.width, p.height),
        (16 * widest(), 16 * LINES.len() as u32)
    );
    assert_eq!(p.rgba.len(), (p.width * p.height * 4) as usize);
    let lit = p.rgba.chunks(4).filter(|px| px[0] > 128).count();
    assert!(lit > 100, "the glyphs drew ink: {lit}");
    assert!(
        p.rgba.chunks(4).all(|px| px[3] == 255),
        "every pixel is opaque"
    );
}

#[test]
fn a_larger_size_draws_a_larger_picture() {
    if let Some(why) = vtium_testscript::qemu_without_seccomp() {
        eprintln!("skipped: {why}");
        return;
    }
    let small =
        draw(helper(), &frit("source=builtin:unscii-8\n"), 8, PICTURE_MAX).expect("a picture");
    let large = draw(
        helper(),
        &frit("source=builtin:unscii-8\n"),
        24,
        PICTURE_MAX,
    )
    .expect("a picture");
    assert_eq!(small.height, 8 * LINES.len() as u32);
    assert_eq!(large.height, 24 * LINES.len() as u32);
    assert!(large.width > small.width);
}

#[test]
fn a_frit_that_does_not_read_draws_nothing_and_says_why() {
    let why = draw(helper(), &frit("source=nosuch:x\n"), 16, PICTURE_MAX).expect_err("no picture");
    assert!(!why.is_empty());
}

#[test]
fn points_become_pixels_at_the_density() {
    assert_eq!(pixel_height(12, 96), 16);
    assert_eq!(pixel_height(10, 96), 13);
    assert_eq!(pixel_height(12, 144), 24);
    assert_eq!(pixel_height(0, 96), 0);
}

/// The TUI's font helper steps, through the real font helper, measure a
/// font and draw a picture of a screen in the built-in fonts and a frit:
/// the font's cell at the height, the grid it gives on the display, and
/// whole character cells of the screen's content that fit the room, one
/// pixel to one pixel.
///
/// References:
/// - ADR-1201 D4: the picture of the console, drawn at the font's own pixel size.
#[test]
fn the_painter_draws_a_picture_of_the_console_in_the_built_in_fonts_and_a_frit() {
    if let Some(why) = vtium_testscript::qemu_without_seccomp() {
        eprintln!("skipped: {why}");
        return;
    }
    let frits = PathBuf::from(vtium_settings::tree::FONT_SETS);
    let tools = tools(frits, PathBuf::from("/nonexistent"), 0);
    for font in ["vtium-builtin", "unifont-icons"] {
        let (cell, face_height) = match answer(|back| tools.cell(font.to_owned(), None, 16, back)) {
            Helped::Celled { cell, .. } => cell.unwrap_or_else(|e| panic!("{font}: {e}")),
            other => panic!("{font}: a cell: {other:?}"),
        };
        let shot = screen_shot(font, cell, face_height);
        let p = painted(&tools, &shot).unwrap_or_else(|e| panic!("{font}: {e}"));
        // the line's 14 columns, and as many of its rows as 300 pixels
        // hold, each glyph at its own pixel size
        let rows = (shot.grid.1 as u32).min(300 / cell.height);
        let size = (14 * cell.width, rows * cell.height);
        assert_eq!((p.width, p.height), size, "{font}");
        assert_eq!(p.rgba.len(), (size.0 * size.1 * 4) as usize);
        let lit = p.rgba.chunks(4).filter(|px| px[0] > 0x40).count();
        assert!(lit > 0, "{font}: the text has ink");
    }
}

/// A bold source with a different shape must replace the synthetic bold.
#[test]
fn the_style_card_draws_the_assigned_bold_face() {
    if let Some(why) = vtium_testscript::qemu_without_seccomp() {
        eprintln!("skipped: {why}");
        return;
    }
    let path = std::env::temp_dir().join(format!("vtium-bold-{}.ttf", std::process::id()));
    let mut bold = vtium_testfont::ttf::test_mono();
    // Only the bold strike maps this character. The regular row never asks for it.
    bold.cmap.push((0xe123, 2));
    bold.cmap.sort_unstable();
    std::fs::write(&path, bold.build()).expect("bold face");
    let mut shot = screen_shot(
        "t",
        vtium_config_core::preview::Cell {
            width: 8,
            height: 16,
        },
        16,
    );
    shot.screen.truncate(2);
    for row in &mut shot.screen {
        row[0].text = "A".to_owned();
    }
    shot.screen[1][0].text = "\u{e123}".to_owned();
    shot.screen[1][0].style.bold = true;
    let regular = "source=builtin:unscii-8\n";
    let styled = format!("{regular}source=outline:{}\nstyle=bold\n", path.display());
    let tools = tools(PathBuf::new(), PathBuf::new(), 0);
    shot.draft = Some(regular.into());
    let synthetic = painted(&tools, &shot).expect("synthetic bold");
    shot.draft = Some(styled.into());
    let assigned = painted(&tools, &shot).expect("assigned bold");
    std::fs::remove_file(path).expect("remove the outline font");
    let half = synthetic.rgba.len() / 2;
    assert_eq!(&synthetic.rgba[..half], &assigned.rgba[..half]);
    assert!(synthetic.rgba[half..] != assigned.rgba[half..]);
}

/// A draft changes just the group it names, as on the console (ADR-1200 D1).
#[test]
fn the_card_obeys_the_sets_drawing_choice() {
    if let Some(why) = vtium_testscript::qemu_without_seccomp() {
        eprintln!("skipped: {why}");
        return;
    }
    let mut shot = screen_shot(
        "t",
        vtium_config_core::preview::Cell {
            width: 8,
            height: 16,
        },
        16,
    );
    shot.screen.truncate(2);
    shot.screen[0][0].text = "█".into();
    shot.screen[1][0].text = "─".into();
    let tools = tools(PathBuf::new(), PathBuf::new(), 0);
    shot.draft = Some("source=builtin:unscii-8\nglyph-source=sprites\n".into());
    let sprites = painted(&tools, &shot).expect("sprites");
    shot.draft =
        Some("source=builtin:unscii-8\nglyph-source=sprites\nglyph-source-box=none\n".into());
    let missing = painted(&tools, &shot).expect("missing");
    let half = sprites.rgba.len() / 2;
    assert_eq!(&sprites.rgba[..half], &missing.rgba[..half]);
    assert!(sprites.rgba[half..] != missing.rgba[half..]);
}

/// A shot of a 640×480 display in `font` at 16 pixels, whose cell is
/// `cell`: every row of the screen holds one line of 14 characters, and
/// the picture takes at most 320×300 pixels.
fn screen_shot(
    font: &str,
    cell: vtium_config_core::preview::Cell,
    face_height: u32,
) -> vtium_config::specimen::Shot {
    use vtium_config_widgets::canvas::Span;
    use vtium_config_widgets::color::Style;
    let display = (640, 480);
    let grid = ((640 / cell.width) as usize, (480 / cell.height) as usize);
    let line = vec![Span {
        text: "vtium ┌─┐ 0123".to_owned(),
        style: Style::PLAIN,
        raw: false,
    }];
    vtium_config::specimen::Shot {
        drawing: Default::default(),
        draft: None,
        font: font.to_owned(),
        height: 16,
        cell,
        face_height,
        display,
        grid,
        screen: vec![line; grid.1],
        palette: vtium_config::specimen::SchemeColors::of(
            &vtium_term::Palette::named("legacy").expect("legacy"),
        ),
        color: true,
        max: (320, 300),
        filter: None,
    }
}

/// The detailed specimen through the real helper, as the TUI and
/// `preview` draw it: a frit's own characters come from the frit, and a
/// character it lacks does not (ADR-1201 D4, D9).
#[test]
fn the_detailed_specimen_marks_what_the_frit_draws_itself() {
    if let Some(why) = vtium_testscript::qemu_without_seccomp() {
        eprintln!("skipped: {why}");
        return;
    }
    use vtium_config::specimen::{DETAIL, Origin, detail};
    let sample = detail(
        &helper(),
        &frit("source=builtin:unscii-8\n"),
        16,
        "C",
        Vec::new(),
    )
    .expect("a specimen");
    let origins = sample.origins();
    let of = |c: char| origins.iter().find(|(x, _)| *x == c).map(|(_, o)| *o);
    assert_eq!(of('A'), Some(Origin::Font));
    // unscii-8 lacks the CJK line, which the built-in fonts draw or nothing
    // does
    assert_ne!(of('日'), Some(Origin::Font));
    // every character of the specimen, each once
    assert!(origins.len() > 200, "{}", origins.len());
    let p = sample.detailed(PICTURE_MAX).expect("a picture");
    assert!(p.height >= 16 * DETAIL.len() as u32 || p.height == PICTURE_MAX.1);
}

/// A script card through the real helper, as the Fonts tab asks for it
/// with the detailed specimen: its sentences run one after another at the
/// card's columns in the frit's cell, as many whole sentences as its rows
/// hold, a character the frit draws is in the ink, and one it lacks is not.
///
/// References:
/// - ADR-1201 D4, its note of 2026-11-29: the script cards.
#[test]
fn a_script_card_draws_its_sentences_in_the_frit_s_cell() {
    if let Some(why) = vtium_testscript::qemu_without_seccomp() {
        eprintln!("skipped: {why}");
        return;
    }
    use vtium_config::specimen::{CardAsk, detail};
    use vtium_script_samples::{After, Sentence, Source};
    use vtium_term::ClusterWidth;
    const fn sentence(text: &'static str) -> Sentence {
        Sentence {
            text,
            english: "",
            source: Source::Vtium,
        }
    }
    const LATIN: [Sentence; 3] = [
        sentence("Be kind."),
        sentence("Be kind to old people."),
        sentence("Hi."),
    ];
    const ETHIOPIC: [Sentence; 1] = [sentence("እህቶቼ ስለ ሳይንስ")];
    let cards = vec![
        CardAsk {
            sentences: &LATIN,
            after: After::Nothing,
            max: (80, 64),
            cluster_width: ClusterWidth::Double,
            braille: None,
        },
        CardAsk {
            sentences: &ETHIOPIC,
            after: After::Nothing,
            max: (80, 64),
            cluster_width: ClusterWidth::Double,
            braille: None,
        },
    ];
    let sample = detail(
        &helper(),
        &frit("source=builtin:unscii-8\n"),
        16,
        "C",
        cards,
    )
    .expect("a specimen");
    let pictures = sample.cards();
    assert_eq!(pictures.len(), 2);
    let ink = |p: &vtium_config::specimen::Picture| {
        p.rgba
            .chunks(4)
            .any(|px| px.get(..3) == Some(&[0xe8, 0xe8, 0xe8][..]))
    };
    // unscii-8's 8 by 8 cell draws twice its size at 16 pixels, so the
    // card holds five columns and four rows: "Be" and "kind.", then "Hi.",
    // since the second sentence would take six rows and is left out
    let latin = pictures[0].as_ref().expect("the Latin card");
    assert_eq!((latin.width, latin.height), (80, 48));
    assert!(ink(latin));
    // unscii-8 has no Ethiopic, so nothing of the card is in the ink
    let ethiopic = pictures[1].as_ref().expect("the Ethiopic card");
    assert!(!ink(ethiopic));

    // a cluster with a spacing mark takes the cells the console's
    // cluster-width rule gives it: one cell under single, two under double
    const HINDI: [Sentence; 1] = [sentence("हो")];
    let width = |rule: ClusterWidth| {
        let card = CardAsk {
            sentences: &HINDI,
            after: After::Nothing,
            max: (80, 64),
            cluster_width: rule,
            braille: None,
        };
        let sample = detail(
            &helper(),
            &frit("source=builtin:unscii-8\n"),
            16,
            "C",
            vec![card],
        )
        .expect("a specimen");
        let picture = sample.cards().remove(0).expect("the Devanagari card");
        picture.width
    };
    let (single, double) = (width(ClusterWidth::Single), width(ClusterWidth::Double));
    assert!(single > 0, "the card draws");
    assert_eq!(double, single * 2, "single {single}, double {double}");
}

/// The Braille card through the real helper takes Braille from where the
/// console does: the configuration's key, else the font set's own
/// `glyph-source-braille=` line, else the built-in font's policy, which
/// has vtium draw it.
///
/// References:
/// - vtium-settings' key table, `glyph-source-braille`: where the console takes Braille from.
#[test]
fn the_braille_card_takes_braille_from_the_configuration_then_the_font_set() {
    if let Some(why) = vtium_testscript::qemu_without_seccomp() {
        eprintln!("skipped: {why}");
        return;
    }
    use vtium_config::specimen::{CardAsk, detail};
    use vtium_font::Source;
    use vtium_script_samples::{After, Sentence};
    const DOTS: [Sentence; 1] = [Sentence {
        text: "\u{28ff}\u{2847}\u{2801}",
        english: "",
        source: vtium_script_samples::Source::Vtium,
    }];
    let card = |frit_text: &str, braille: Option<Source>| {
        let ask = CardAsk {
            sentences: &DOTS,
            after: After::Nothing,
            max: (80, 16),
            cluster_width: vtium_term::ClusterWidth::Double,
            braille,
        };
        detail(&helper(), &frit(frit_text), 16, "C", vec![ask])
            .expect("a specimen")
            .cards()
            .remove(0)
            .expect("the Braille card")
            .rgba
    };
    const PLAIN: &str = "source=builtin:unifont\n";
    const OWN: &str = "source=builtin:unifont\nglyph-source-braille=font\n";
    let dots = card(PLAIN, Some(Source::Sprites));
    let glyphs = card(PLAIN, Some(Source::Font));
    assert_ne!(
        dots, glyphs,
        "unifont's braille glyphs are not vtium's dots"
    );
    // no source named anywhere: vtium draws Braille
    assert_eq!(card(PLAIN, None), dots);
    // the font set's own line, where the configuration names none
    assert_eq!(card(OWN, None), glyphs);
    // the configuration's key over the font set's line
    assert_eq!(card(OWN, Some(Source::Sprites)), dots);
}

#[test]
fn a_picture_is_clipped_to_its_area_in_whole_cells() {
    if let Some(why) = vtium_testscript::qemu_without_seccomp() {
        eprintln!("skipped: {why}");
        return;
    }
    // unscii-8 at 16 pixels: 16x16 cells; 100x40 pixels hold 6 by 2
    let p = draw(helper(), &frit("source=builtin:unscii-8\n"), 16, (100, 40)).expect("a picture");
    assert_eq!((p.width, p.height), (96, 32));
    assert_eq!(p.rgba.len(), 96 * 32 * 4);
}

#[test]
fn a_size_taller_than_its_area_has_no_picture() {
    let why =
        draw(helper(), &frit("source=builtin:unscii-8\n"), 24, (400, 20)).expect_err("too tall");
    assert!(why.contains("preview area"), "{why}");
}

#[test]
fn no_picture_is_larger_than_the_cap() {
    if let Some(why) = vtium_testscript::qemu_without_seccomp() {
        eprintln!("skipped: {why}");
        return;
    }
    let (w, h) = PICTURE_MAX;
    assert!(
        u64::from(w) * u64::from(h) * 4 <= 4 << 20,
        "at most 4 MiB of pixels"
    );
    // the largest size at the densest display the console believes
    let height = pixel_height(32, 1000);
    match draw(
        helper(),
        &frit("source=builtin:unscii-8\n"),
        height,
        PICTURE_MAX,
    ) {
        Ok(p) => assert!(p.width <= w && p.height <= h),
        Err(why) => assert!(why.contains("preview area"), "{why}"),
    }
}

/// The TUI's font helper steps draw a picture through an effect with the
/// color maps read from the folder they are given, the one the Effects tab
/// lists from, and under the trust rule of the user they are given. A
/// vtlook whose color map sits there and is active is drawn through; in
/// another folder, or under another user's rule, the same files fail and
/// the picture stays as the font helper drew it.
///
/// References:
/// - ADR-1205 D4: the gate, the batch and the trust rule.
/// - ADR-1205 D8: the preview draws a frame through the effect as the console's CPU path does.
#[test]
fn the_filterer_reads_color_maps_from_its_folder_under_its_user_s_rule() {
    use vtium_config::specimen::{Filter, Filtered, Outcome};
    if let Some(why) = vtium_testscript::qemu_without_seccomp() {
        eprintln!("skipped: {why}");
        return;
    }
    // a folder that nobody else can write, as the trust rule asks
    let looks = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target")
        .join(format!("vtium-config-filterer-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&looks);
    std::fs::create_dir_all(&looks).expect("the folder");
    let looks = looks.canonicalize().expect("the folder");
    // a 2×2×2 table that maps every color to black
    let mut cube = "LUT_3D_SIZE 2\n".to_owned();
    for _ in 0..8 {
        cube.push_str("0 0 0\n");
    }
    std::fs::write(looks.join("dark.cube"), cube).expect("the color map");
    std::fs::write(
        looks.join("dark.vtlook"),
        "version = 1\n[color cube]\nfile = dark.cube\n",
    )
    .expect("the vtlook");
    let filtered = Filtered {
        filter: Filter::Vtlook {
            name: "dark".to_owned(),
            file: looks.join("dark.vtlook"),
        },
        active: vec![looks.join("dark.cube")],
        shaders: Vec::new(),
    };
    let euid = rustix::process::geteuid().as_raw();
    let frits = PathBuf::from(vtium_settings::tree::FONT_SETS);
    // the picture the font helper draws with no effect
    let plain_tools = tools(frits.clone(), looks.clone(), euid);
    let (cell, face_height) =
        match answer(|back| plain_tools.cell("vtium-builtin".to_owned(), None, 16, back)) {
            Helped::Celled { cell, .. } => cell.expect("the built-in font's cell"),
            other => panic!("a cell: {other:?}"),
        };
    let shot = screen_shot("vtium-builtin", cell, face_height);
    let plain = painted(&plain_tools, &shot).expect("a picture");
    assert!(
        plain.rgba.chunks(4).any(|px| px[..3] != [0, 0, 0]),
        "the plain picture is not all black"
    );
    let through = |looks: PathBuf, euid: u32| {
        let shot = vtium_config::specimen::Shot {
            filter: Some(filtered.clone()),
            ..shot.clone()
        };
        let tools = tools(frits.clone(), looks, euid);
        match answer(|back| tools.picture(shot, back)) {
            Helped::Filtered { picture, outcome } => (picture, outcome),
            other => panic!("a filtered picture: {other:?}"),
        }
    };
    let (picture, outcome) = through(looks.clone(), euid);
    assert_eq!(outcome, Outcome::Applied);
    assert!(
        picture.rgba.chunks(4).all(|px| px == [0, 0, 0, 255]),
        "every pixel black"
    );
    // another folder holds no such color map
    let (picture, outcome) = through(looks.join("none"), euid);
    assert!(matches!(outcome, Outcome::Failed(_)), "{outcome:?}");
    assert_eq!(picture, plain);
    // another user's rule refuses these files
    let (picture, outcome) = through(looks.clone(), 4242);
    assert!(matches!(outcome, Outcome::Failed(_)), "{outcome:?}");
    assert_eq!(picture, plain);
    let _ = std::fs::remove_dir_all(&looks);
}

/// A cursor file with a red square at each nominal size.
fn xcursor(sizes: &[u32]) -> Vec<u8> {
    let mut out = b"Xcur".to_vec();
    let mut put = |v: u32| out.extend_from_slice(&v.to_le_bytes());
    put(16);
    put(0x1_0000);
    let count = u32::try_from(sizes.len()).expect("test sizes");
    put(count);
    let mut offset = 16 + count * 12;
    for &size in sizes {
        put(0xfffd_0002);
        put(size);
        put(offset);
        offset += 36 + size * size * 4;
    }
    for &size in sizes {
        for v in [36, 0xfffd_0002, size, 1, size, size, 0, 0, 0] {
            put(v);
        }
        for _ in 0..size * size {
            put(0xffff_0000);
        }
    }
    out
}

/// The TUI's step for a pointer theme's card: the real font helper draws
/// the five pointers of vtium's own SVG pointer file, each in a square of
/// its own; and of a cursor theme's folder it draws each shape from the
/// first of its files that draws, `xterm` serving the text pointer where
/// `text` does not draw, while a shape whose only file does not draw keeps
/// vtium's own picture, and so does a shape the folder has no file for.
///
/// References:
/// - ADR-1309 D3 and D5: which file of a cursor theme serves each shape, and the font helper draws it.
#[test]
fn the_font_helper_draws_a_pointer_theme_s_card() {
    use vtium_config::specimen::pointers::{Card, Got};
    use vtium_term::PointerShape;
    if let Some(why) = vtium_testscript::qemu_without_seccomp() {
        eprintln!("skipped: {why}");
        return;
    }
    let tools = tools(
        PathBuf::from("/nonexistent"),
        PathBuf::from("/nonexistent"),
        0,
    );
    let card = |theme: PathBuf, size: u32| -> Card {
        match answer(|back| tools.pointers(theme.clone(), size, (400, 200), back)) {
            Helped::Pointers {
                theme: t,
                size: s,
                result,
            } if t == theme && s == size => result.unwrap_or_else(|e| panic!("a card: {e}")),
            other => panic!("a pointer theme's card: {other:?}"),
        }
    };
    let paper = [0x10u8, 0x10, 0x10];
    let svg = PathBuf::from(vtium_settings::tree::POINTERS);
    let own = card(svg, 16);
    assert!(
        own.shapes.iter().all(|(_, g)| *g == Got::Drawn),
        "{:?}",
        own.shapes
    );
    let p = &own.picture;
    // five squares side by side in one row, each with a pointer in it
    let square = p.width / 5;
    assert!(
        square >= 64 && p.height == square,
        "{}×{}",
        p.width,
        p.height
    );
    for i in 0..5 {
        let inked = (0..p.height).any(|y| {
            (i * square..(i + 1) * square).any(|x| {
                let at = usize::try_from((y * p.width + x) * 4).unwrap_or(0);
                p.rgba.get(at..at + 3).is_some_and(|px| px != paper)
            })
        });
        assert!(inked, "square {i} holds a pointer");
    }

    let theme = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target")
        .join(format!("vtium-config-pointer-theme-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&theme);
    std::fs::create_dir_all(theme.join("cursors")).expect("the folder");
    std::fs::write(theme.join("cursors/default"), xcursor(&[24, 48])).expect("the arrow");
    // the text pointer's first file does not draw, so its second serves
    std::fs::write(theme.join("cursors/text"), b"not a cursor").expect("the text pointer");
    std::fs::write(theme.join("cursors/xterm"), xcursor(&[24])).expect("the text pointer");
    std::fs::write(theme.join("cursors/pointer"), b"not a cursor").expect("the hand");
    let folder = card(theme.clone(), 24);
    let _ = std::fs::remove_dir_all(&theme);
    let got = |shape| {
        folder
            .shapes
            .iter()
            .find(|(s, _)| *s == shape)
            .map(|(_, g)| g.clone())
    };
    assert_eq!(got(PointerShape::Default), Some(Got::Drawn));
    assert_eq!(got(PointerShape::Text), Some(Got::Drawn));
    assert!(matches!(got(PointerShape::Pointer), Some(Got::Refused(_))));
    assert_eq!(got(PointerShape::Wait), Some(Got::Missing));
    assert_eq!(got(PointerShape::EwResize), Some(Got::Missing));
    // The sample takes the 48-pixel strike even on a 24-pixel console.
    let red = folder
        .picture
        .rgba
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|&&px| px == [255, 0, 0, 255])
        .count();
    assert_eq!(red, 48 * 48 + 24 * 24);
    // the arrow's red fills the middle of the first square
    let p = &folder.picture;
    let square = p.width / 5;
    let mid = usize::try_from((square / 2 * p.width + square / 2) * 4).unwrap_or(0);
    assert_eq!(p.rgba.get(mid..mid + 4), Some(&[0xff, 0, 0, 0xff][..]));
}

/// A pointer card needs an answer for the shape it asked for. A missing
/// answer must never fill the card with the boxes for missing shapes.
#[test]
fn a_pointer_card_needs_an_answer_for_the_requested_shape() {
    use std::os::unix::fs::PermissionsExt;
    use vtium_config::serve::{
        DESCRIPTION_REVISION, FRAME_DONE, FRAME_FAILED, FRAME_GREETING, FRAME_POINTER, PROTOCOL,
        PointerPicture, write_frame,
    };
    use vtium_config::specimen::pointers::Got;
    use vtium_config_core::words;
    use vtium_term::PointerShape::{Default as Arrow, Text};

    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("pointer-answers");
    std::fs::create_dir_all(dir.join("cursors")).unwrap();
    std::fs::write(dir.join("cursors/default"), b"arrow").unwrap();
    let program = dir.join("stand-in");
    std::fs::write(
        &program,
        r#"#!/bin/sh
[ "$1" = --protocol ] || exit 1
cat "$0.reply"
while read -r line; do :; done
"#,
    )
    .unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
    let mut tools = tools(dir.clone(), dir.clone(), 0);
    tools.helper = Helper::at(program);
    let ask = |reply: Vec<u8>| {
        std::fs::write(dir.join("stand-in.reply"), reply).unwrap();
        answer(|back| tools.pointers(dir.clone(), 24, (400, 200), back))
    };
    let greeting = |number: u32| {
        let mut reply = Vec::new();
        let mut payload = number.to_le_bytes().to_vec();
        payload.extend_from_slice(&DESCRIPTION_REVISION.to_le_bytes());
        payload.push(b'v');
        write_frame(&mut reply, FRAME_GREETING, &payload).unwrap();
        reply
    };
    let newer = ask(greeting(PROTOCOL + 1));
    assert!(
        matches!(&newer, Helped::Unavailable(why) if why == words::NEWER_VTIUM),
        "{newer:?}"
    );
    let mut failed = Vec::new();
    write_frame(&mut failed, FRAME_FAILED, b"old").unwrap();
    assert!(matches!(ask(failed), Helped::Unavailable(why) if why == words::older_helper("old")));
    assert!(
        matches!(ask(Vec::new()), Helped::Pointers { result: Err(why), .. } if why == words::HELPER_TOO_SLOW)
    );

    let picture = |shape, width, pixels: usize| {
        let mut reply = greeting(PROTOCOL);
        let drawn = PointerPicture {
            size: 16,
            width,
            height: 2,
            hot: (0, 0),
            rgba: vec![255; pixels * 4],
        };
        write_frame(&mut reply, FRAME_POINTER, &drawn.payload(shape)).unwrap();
        write_frame(&mut reply, FRAME_DONE, &[]).unwrap();
        reply
    };
    let good = ask(picture(Arrow, 2, 4));
    assert!(
        matches!(&good, Helped::Pointers { result: Ok(card), .. } if card.shapes.first() == Some(&(Arrow, Got::Drawn))),
        "{good:?}"
    );
    let mut empty = greeting(PROTOCOL);
    write_frame(&mut empty, FRAME_DONE, &[]).unwrap();
    for reply in [
        empty,
        picture(Arrow, 2, 3),
        picture(Text, 2, 4),
        picture(Arrow, 0, 0),
    ] {
        assert!(matches!(
            ask(reply),
            Helped::Pointers { result: Err(_), .. }
        ));
    }
}

/// Every description the describing step sends, until it has sent one for
/// each of `count` files. The wait is bounded only so that a test fails
/// instead of hanging.
fn described(
    tools: &Tools,
    paths: Vec<PathBuf>,
) -> Vec<(PathBuf, vtium_config::discover::Described)> {
    let count = paths.len();
    let (sent, came) = mpsc::channel();
    let back = Back::new(Some(Arc::new(move || {
        let _ = sent.send(());
    })));
    tools.describe(vtium_config_core::discover::Scan::new(paths), &back);
    let mut out = Vec::new();
    while out.len() < count {
        came.recv_timeout(Duration::from_secs(60))
            .expect("the step answers");
        for answer in back.take() {
            match answer {
                Helped::Described(vtium_config_core::discover::Update::Rows(_, some)) => {
                    out.extend(some)
                }
                Helped::Described(vtium_config_core::discover::Update::Reset(_)) => out.clear(),
                Helped::Described(vtium_config_core::discover::Update::Greeting(_, _)) => {}
                other => panic!("descriptions: {other:?}"),
            }
        }
    }
    out
}

/// The describing step keeps what the font helper said of each font file,
/// but even a complete cache requires a valid greeting. A helper that
/// only greets can serve a hit. It cannot describe a changed file.
///
/// References:
/// - ADR-1205 D3: the font helper describes the font files while the TUI goes on reading keys.
#[test]
fn the_describing_step_asks_the_font_helper_only_about_new_or_changed_files() {
    use vtium_config::discover::Described;
    if let Some(why) = vtium_testscript::qemu_without_seccomp() {
        eprintln!("skipped: {why}");
        return;
    }
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target")
        .join(format!(
            "vtium-config-describe-cache-{}",
            std::process::id()
        ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the folder");
    let font = dir.join("ter-u16n.bdf");
    std::fs::copy(vtium_settings::tree::TERMINUS, &font).expect("the font is copied");
    let mut first = tools(dir.clone(), dir.clone(), 0);
    let file = dir.join("cache/vtium-config/fonts");
    first.fonts_cache = Some(CacheFile::new(file.clone()));
    let fresh = described(&first, vec![font.clone()]);
    let family = |d: &[(PathBuf, Described)]| match d {
        [(path, Described::Font(d))] if *path == font => d.faces.first().map(|f| f.family.clone()),
        other => panic!("one description: {other:?}"),
    };
    assert_eq!(family(&fresh).as_deref(), Some("Terminus"));
    let no_helper = Tools {
        helper: Helper::at("/nonexistent/vtium-config"),
        ..first.clone()
    };
    let saved = std::fs::read(&file).unwrap();
    assert!(matches!(
        described(&no_helper, vec![font.clone()])[0].1,
        Described::Unknown(_)
    ));
    assert_eq!(std::fs::read(&file).unwrap(), saved);
    let mut greeting = first.clone();
    greeting.helper = Helper::at(dir.join("greeting"));
    scan::helper(&greeting.helper.program, &[1, 1]);
    for i in [1, 2] {
        std::fs::OpenOptions::new()
            .write(true)
            .open(dir.join(format!("greeting.{i}")))
            .unwrap()
            .set_len(17)
            .unwrap();
    }
    assert_eq!(described(&greeting, vec![font.clone()]), fresh);
    std::fs::File::options()
        .append(true)
        .open(&font)
        .and_then(|mut f| std::io::Write::write_all(&mut f, b"\n"))
        .expect("the font changes");
    let changed = described(&greeting, vec![font.clone()]);
    assert!(
        matches!(changed.as_slice(), [(_, Described::Unknown(_))]),
        "a changed font goes to the font helper: {changed:?}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// This bitmap has Latin letters and no box drawing, CJK, or emoji.
/// The Fonts tab shows only the font's own ink and keeps its actual grid
/// when the picture grows.
#[test]
fn the_fonts_card_fits_the_pane_and_keeps_the_grid() {
    if let Some(why) = vtium_testscript::qemu_without_seccomp() {
        eprintln!("skipped: {why}");
        return;
    }
    let path = std::env::temp_dir().join(format!("vtium-card-{}.psf", std::process::id()));
    let bytes = vtium_testfont::small8x16()
        .expect("bitmap")
        .psf1()
        .expect("PSF");
    std::fs::write(&path, bytes).expect("write the bitmap");
    let tools = tools(PathBuf::new(), PathBuf::new(), 0);
    let card = |max, display| {
        let name = path.to_string_lossy().into_owned();
        match answer(|back| tools.specimen(name, 16, (max, display), Default::default(), back)) {
            Helped::Detailed { result, .. } => result.expect("a sample"),
            other => panic!("a sample: {other:?}"),
        }
    };
    let (small, _) = card((320, 96), (1920, 1080));
    let (large, summary) = card((920, 198), (1920, 1080));
    let (limited, _) = card((920, 198), (320, 96));
    std::fs::remove_file(path).expect("remove the bitmap");
    assert_eq!(summary.grid, Some((240, 67)));
    assert!(summary.covered < summary.of);
    assert!(small == limited);
    assert!(small.width <= 320 && small.height <= 96);
    assert!((640..=920).contains(&large.width), "{}", large.width);
    assert!((144..=198).contains(&large.height), "{}", large.height);
    let pixels = large.rgba.as_chunks::<4>().0;
    assert!(pixels.contains(&[255; 4]));
    assert!(
        pixels
            .iter()
            .all(|p| *p == [0, 0, 0, 255] || *p == [255; 4])
    );
    let rows = pixels.chunks_exact(large.width as usize);
    for pair in rows.collect::<Vec<_>>().as_chunks::<2>().0 {
        assert_eq!(pair[0], pair[1]);
        assert!(pair[0].as_chunks::<2>().0.iter().all(|p| p[0] == p[1]));
    }
}

/// Only A and W are mapped. The tab draws them side by side at the
/// larger outline size without a single fallback glyph between them.
#[test]
fn the_fonts_card_uses_only_the_outline_letters_that_exist() {
    if let Some(why) = vtium_testscript::qemu_without_seccomp() {
        eprintln!("skipped: {why}");
        return;
    }
    let path = std::env::temp_dir().join(format!("vtium-card-{}.ttf", std::process::id()));
    let mut face = vtium_testfont::ttf::test_mono();
    face.cmap
        .retain(|&(code, _)| matches!(code, 0x20 | 0x41 | 0x57));
    std::fs::write(&path, face.build()).expect("write the outline font");
    let tools = tools(PathBuf::new(), PathBuf::new(), 0);
    let name = path.to_string_lossy().into_owned();
    let card = vtium_config::specimen::CardAsk {
        sentences: &[vtium_script_samples::Sentence {
            text: "Aእ",
            english: "",
            source: vtium_script_samples::Source::Vtium,
        }],
        after: vtium_script_samples::After::Nothing,
        max: (160, 64),
        cluster_width: vtium_term::ClusterWidth::Double,
        braille: None,
    };
    let text = (String::new(), vec![card]);
    let ((sample, summary), other) =
        match answer(|back| tools.specimen(name, 16, ((920, 198), (1920, 1080)), text, back)) {
            Helped::Detailed {
                result, mut cards, ..
            } => (result.expect("a sample"), cards.remove(0).expect("a card")),
            other => panic!("a sample: {other:?}"),
        };
    std::fs::remove_file(path).expect("remove the outline font");
    assert_eq!(summary.covered, 2);
    assert_eq!(summary.cell.height, 16);
    assert_eq!(sample.height, 32);
    assert_eq!(sample.width, 32);
    assert!(other.rgba.as_chunks::<4>().0.contains(&[255; 4]));
    for line in other.rgba.as_chunks::<4>().0.chunks(other.width as usize) {
        assert!(line[16..].iter().all(|p| *p == [0, 0, 0, 255]));
    }
    assert!(sample.rgba.as_chunks::<4>().0.contains(&[255; 4]));
}

/// A face with only spaces and Carian letters has no character in the
/// standard sample. Its description can arrive after the first preview.
#[test]
fn the_fonts_card_uses_the_faces_own_coverage() {
    use vtium_config_core::fixture::padnoir;
    use vtium_config_core::found::Fonts;
    use vtium_config_core::preview::{Facts, Machine, Pictures, Place, Preview, Source};
    use vtium_config_core::ui::{Effect, Live, Shared};

    if let Some(why) = vtium_testscript::qemu_without_seccomp() {
        eprintln!("skipped: {why}");
        return;
    }
    let path = std::env::temp_dir().join(format!("vtium-carian-{}.ttf", std::process::id()));
    let mut face = vtium_testfont::ttf::test_mono();
    face.cmap = vec![(0x20, 1), (0xa0, 1)];
    face.cmap.extend((0x102a0..=0x102d0).map(|c| (c, 2)));
    std::fs::write(&path, face.build()).expect("write the outline font");

    let tools = tools(PathBuf::new(), PathBuf::new(), 0);
    let mut shared = padnoir::shared();
    shared.console.live = Live::NotVtium;
    shared.console.graphics = true;
    let mut file = shared.found.fonts.files()[0].clone();
    file.resource.path = path.clone();
    file.described = None;
    shared.found.fonts = Fonts::new(vec![file]);
    let facts = Facts::of(&Machine::default(), (100, 30), Some((8, 16)), true, None);
    let ask = |shared: &Shared, pictures: &mut Pictures| {
        let preview = Preview::of(
            shared,
            &facts,
            Source::Font {
                font: path.to_str(),
                detail: true,
            },
        );
        let asked = pictures.ask(&preview, Place::new(1, 10, 60, 8));
        pictures.unanswered();
        asked.effects
    };
    let mut pictures = Pictures::default();
    assert_eq!(ask(&shared, &mut pictures).len(), 1);
    shared
        .found
        .fonts
        .describe(described(&tools, vec![path.clone()]));
    let Some(Effect::Specimen {
        font,
        height,
        max,
        display,
        extra,
        cards,
    }) = ask(&shared, &mut pictures).pop()
    else {
        panic!("the description refreshes the preview");
    };
    assert_eq!(extra.chars().count(), 32);
    assert!(
        extra
            .chars()
            .all(|c| (0x102a0..=0x102d0).contains(&u32::from(c)))
    );
    let got = answer(|back| tools.specimen(font, height, (max, display), (extra, cards), back));
    std::fs::remove_file(path).expect("remove the outline font");
    let Helped::Detailed { result, .. } = got else {
        panic!("a sample")
    };
    let (picture, summary) = result.expect("a sample of Carian");
    assert_eq!(summary.covered, 0);
    assert!(picture.rgba.as_chunks::<4>().0.contains(&[255; 4]));
}

#[path = "common/scan.rs"]
mod scan;

/// The describing thread on a private machine. Each start of the
/// stand-in gives the revision at that position.
fn scanning(name: &str, revisions: &[u8]) -> (Tools, PathBuf) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut t = tools(dir.clone(), dir.clone(), 0);
    t.helper = Helper::at(dir.join("helper"));
    t.fonts_cache = Some(CacheFile::new(dir.join("fonts")));
    scan::helper(&t.helper.program, revisions);
    (t, dir)
}

#[test]
fn scan_checks_a_full_cache_and_retries_one_silent_start() {
    use vtium_config::discover::Described;
    let (t, dir) = scanning("scan-full", &[1, 0, 1, 2, 0, 0, 2]);
    let file = dir.join("one.ttf");
    std::fs::write(&file, []).unwrap();
    // Both successful cache hits have only a greeting available.
    for i in [3, 7] {
        std::fs::OpenOptions::new()
            .write(true)
            .open(dir.join(format!("helper.{i}")))
            .unwrap()
            .set_len(17)
            .unwrap();
    }
    let answers = || described(&t, vec![file.clone()]);
    let starts = || std::fs::read_to_string(dir.join("helper.count")).unwrap();
    let old = answers();
    assert_eq!(old[0].1, Described::NotAFont("OLD".into()));
    assert_eq!(starts(), "1\n");
    assert_eq!(answers(), old);
    assert_eq!(starts(), "3\n");
    let new = answers();
    assert_eq!(new[0].1, Described::NotAFont("NEW".into()));
    let saved = std::fs::read(dir.join("fonts")).unwrap();
    assert_eq!(&saved[..20], b"vtfonts\n\x02\0\0\0\x01\0\0\0\x02\0\0\0");
    assert!(
        matches!(&answers()[0].1,Described::Unknown(why) if why==vtium_config_core::words::HELPER_TOO_SLOW)
    );
    assert_eq!(starts(), "6\n");
    assert_eq!(std::fs::read(dir.join("fonts")).unwrap(), saved);
    assert_eq!(answers(), new);
    assert_eq!(starts(), "7\n");
}

#[test]
fn scan_keeps_the_first_512_of_600_answers_for_the_next_start() {
    use vtium_config::discover::Described;
    let (t, dir) = scanning("scan-interrupted", &[1, 1, 1]);
    let paths: Vec<_> = (0..1000)
        .map(|i| {
            let p = dir.join(format!("{i}.ttf"));
            std::fs::write(&p, []).unwrap();
            p
        })
        .collect();
    // Child three closes its output after 88 more answers. No replacement starts.
    std::fs::OpenOptions::new()
        .write(true)
        .open(dir.join("helper.3"))
        .unwrap()
        .set_len(17 + 88 * 11)
        .unwrap();
    let rows = described(&t, paths.clone());
    assert!(
        rows[..600]
            .iter()
            .all(|(_, d)| matches!(d, Described::NotAFont(_)))
    );
    assert!(
        rows[600..]
            .iter()
            .all(|(_, d)| matches!(d, Described::Unknown(_)))
    );
    let saved = std::fs::read(dir.join("fonts")).unwrap();
    assert_eq!(
        &saved[..24],
        b"vtfonts\n\x02\0\0\0\x01\0\0\0\x01\0\0\0\0\x02\0\0"
    );
    let mut again = t.clone();
    again.helper = Helper::at(dir.join("again"));
    scan::helper(&again.helper.program, &[1, 1]);
    let rows = described(&again, paths);
    assert_eq!(rows.len(), 1000);
    assert!(
        rows.iter()
            .all(|(_, d)| matches!(d, Described::NotAFont(_)))
    );
    assert_eq!(
        std::fs::read_to_string(dir.join("again.count")).unwrap(),
        "2\n"
    );
}

#[test]
fn scan_never_merges_unasked_files_from_another_pair() {
    use vtium_config::discover::Described;
    let (t, dir) = scanning("scan-pairs", &[1, 2, 2]);
    let a = dir.join("a.ttf");
    let b = dir.join("b.ttf");
    std::fs::write(&a, []).unwrap();
    std::fs::write(&b, []).unwrap();
    let old = described(&t, vec![a.clone()]);
    assert_eq!(old[0].1, Described::NotAFont("OLD".into()));
    let next = described(&t, vec![b.clone()]);
    assert_eq!(next[0].1, Described::NotAFont("NEW".into()));
    let rows = described(&t, vec![a.clone(), b.clone()]);
    assert_eq!(
        rows,
        [
            (b, Described::NotAFont("NEW".into())),
            (a, Described::NotAFont("NEW".into()))
        ]
    );
    assert_eq!(
        std::fs::read_to_string(dir.join("helper.count")).unwrap(),
        "3\n"
    );
}

#[test]
fn a_superseded_scan_cannot_overwrite_a_newer_save() {
    use vtium_config_core::discover::{Described, Scan, Update};
    let (old, dir) = scanning("scan-writers", &[1, 1, 1]);
    let paths: Vec<_> = (0..513)
        .map(|i| {
            let path = dir.join(format!("{i}.ttf"));
            std::fs::write(&path, []).unwrap();
            path
        })
        .collect();
    let mut new = old.clone();
    new.helper = Helper::at(dir.join("new"));
    scan::helper(&new.helper.program, &[2]);
    // Hold the old worker in the wake callback after each batch.
    // Let the new scan finish before the old worker can save.
    let (sent, came) = mpsc::channel();
    let (resume, held) = mpsc::channel();
    let held = std::sync::Mutex::new(held);
    let back = Back::new(Some(Arc::new(move || {
        let _ = sent.send(());
        let _ = held.lock().unwrap().recv_timeout(Duration::from_secs(60));
    })));
    old.describe(Scan::new(paths.clone()), &back);
    let mut seen = 0;
    let mut saved = None;
    while seen < paths.len() {
        came.recv_timeout(Duration::from_secs(60))
            .expect("the old worker answers");
        for update in back.take() {
            if let Helped::Described(Update::Rows(_, rows)) = update {
                seen += rows.len();
                let file = dir.join("fonts");
                if let Some(bytes) = &saved {
                    assert!(
                        std::fs::read(&file).unwrap() == *bytes,
                        "old worker saved after {seen} answers"
                    );
                } else {
                    assert!(seen < 512);
                    let answers = described(&new, vec![paths[0].clone()]);
                    assert_eq!(answers[0].1, Described::NotAFont("NEW".into()));
                    saved = Some(std::fs::read(&file).unwrap());
                }
            }
        }
        resume.send(()).unwrap();
    }
    assert_eq!(seen, 513);
}
