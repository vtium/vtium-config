use std::io::Write;
use std::path::PathBuf;
use std::sync::Arc;

use vtium_font::set::{Set, SetFace};
use vtium_font::{Cell, Script, Style, Variant};

use crate::made::Made;
use crate::serve::{ASK, FRAME_FAILED, FritText, ServeRequest};

use super::draw::*;
use super::helper::*;
use super::lines::*;
use super::shot::*;
use super::*;
use crate::scratch::Scratch;

/// A helper started as an account holds that account's uid and gid in
/// all four places and no supplementary group, or vtium-config refuses
/// it: a saved uid of 0 would let it take root back, and a group left
/// over from root reads what that group may read.
#[test]
fn a_helper_started_as_an_account_holds_that_account_alone() {
    let status = |uid: &str, gid: &str, groups: &str| {
        format!("Name:\tvtium-config\nUid:\t{uid}\nGid:\t{gid}\nGroups:\t{groups}\n")
    };
    let nobody = "65534\t65534\t65534\t65534";
    let account = (65534, 65534);
    assert_eq!(holds_account(&status(nobody, nobody, ""), account), Ok(()));
    for (uid, gid, groups, said) in [
        ("65534\t65534\t0\t65534", nobody, "", "uids"),
        (nobody, "65534\t0\t65534\t65534", "", "gids"),
        (nobody, nobody, "0 10", "supplementary groups"),
        ("65534\t65534", nobody, "", "uids"),
    ] {
        let why = holds_account(&status(uid, gid, groups), account).unwrap_err();
        assert!(why.contains(said), "{why}");
    }
    assert!(holds_account("Name:\tx\n", account).is_err());
}

/// A pipe whose reader is gone.
struct Closed;

impl Write for Closed {
    fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
        Err(std::io::ErrorKind::BrokenPipe.into())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn failed_frame(why: &str) -> Vec<u8> {
    let mut bytes = FRAME_FAILED.to_le_bytes().to_vec();
    bytes.extend(u32::try_from(why.len()).unwrap_or(0).to_le_bytes());
    bytes.extend(why.as_bytes());
    bytes
}

fn any_request() -> ServeRequest {
    request(
        ASK,
        &FritText {
            name: "tiny".to_owned(),
            text: String::new(),
        },
        Cell {
            width: 8,
            height: 16,
        },
        Vec::new(),
    )
}

/// A sample of the built-in fonts alone, as a frit that sends no
/// glyphs draws.
fn builtin_only(cell: Cell) -> Sample {
    Sample {
        lines: Vec::new(),
        extra: String::new(),
        cell,
        face_height: cell.height,
        sets: Vec::new(),
        view: View::Plain,
        scripts: Vec::new(),
        made: Vec::new(),
        cards: Vec::new(),
        card_sets: Vec::new(),
        card_braille: None,
    }
}

fn shot(
    display: (u32, u32),
    grid: (usize, usize),
    screen: Vec<vtium_config_widgets::canvas::Row>,
    max: (u32, u32),
) -> Shot {
    Shot {
        font: "unifont".to_owned(),
        height: 16,
        cell: Cell {
            width: 8,
            height: 16,
        },
        face_height: 16,
        display,
        grid,
        screen,
        palette: SchemeColors::of(&vtium_term::Palette::named("vga").expect("vga")),
        color: true,
        max,
        fill: false,
        filter: None,
    }
}

fn px(p: &Picture, x: u32, y: u32) -> [u8; 3] {
    let at = ((y * p.width + x) * 4) as usize;
    [p.rgba[at], p.rgba[at + 1], p.rgba[at + 2]]
}

/// Each cell is drawn in its colors from the palette the shot names,
/// and the display past the grid in the palette's background.
#[test]
fn a_picture_of_the_console_draws_each_cell_in_the_palette_s_colors() {
    use vtium_config_widgets::canvas::Span;
    use vtium_config_widgets::color::{Color, Style};
    let cell = Cell {
        width: 8,
        height: 16,
    };
    let row = vec![
        Span {
            text: " ".to_owned(),
            style: Style {
                fg: Some(Color::Black),
                bg: Some(Color::Green),
                ..Style::PLAIN
            },
            raw: false,
        },
        Span {
            text: "\u{2588}".to_owned(),
            style: Style::text(Color::Red),
            raw: false,
        },
    ];
    // a 24x40 display holds 3 by 2 cells of 8x16, and the second row's
    // text takes all 3 columns
    let p = builtin_only(cell)
        .screen(&shot((24, 40), (3, 2), vec![row, plain("abc")], (24, 40)))
        .expect("a picture");
    assert_eq!((p.width, p.height), (24, 32));
    // vga's green, its red, then the background past the short row
    assert_eq!(px(&p, 4, 8), [0, 170, 0]);
    assert_eq!(px(&p, 12, 8), [170, 0, 0]);
    assert_eq!(px(&p, 20, 8), [0, 0, 0]);
    // with no color, the block is the default colors
    let mut plain = shot((24, 20), (3, 1), Vec::new(), (24, 20));
    plain.color = false;
    plain.screen = vec![vec![Span {
        text: " ".to_owned(),
        style: Style {
            fg: Some(Color::Black),
            bg: Some(Color::Green),
            ..Style::PLAIN
        },
        raw: false,
    }]];
    let p = builtin_only(cell).screen(&plain).expect("a picture");
    assert_eq!(px(&p, 4, 8), [0, 0, 0]);
}

/// The detailed specimen holds every printable ASCII character, Latin
/// letters with accents, box drawing and blocks, symbols and arrows,
/// and Greek, Cyrillic, CJK and emoji, each line at most 40 cells.
#[test]
fn the_detailed_specimen_holds_each_range() {
    let all: String = DETAIL.concat();
    for c in ' '..='~' {
        assert!(all.contains(c), "{c:?}");
    }
    for c in [
        'é', 'ß', 'Ł', '“', '─', '╬', '█', '▖', '€', '→', '✓', 'Ω', 'Я', '日', '한', '😀',
    ] {
        assert!(all.contains(c), "{c:?}");
    }
    for line in DETAIL {
        assert!(vtium_config_widgets::canvas::width(line) <= 40, "{line}");
    }
}

/// Each character shows where it comes from: one the built-in font
/// draws is grey, and one nothing draws is an empty grey box.
#[test]
fn a_missing_character_is_an_empty_box_and_a_built_in_one_is_grey() {
    let cell = Cell {
        width: 8,
        height: 16,
    };
    let mut sample = builtin_only(cell);
    sample.lines = vec!["\u{2588}\u{10fffd}"];
    assert_eq!(
        sample.origins(),
        [
            ('\u{2588}', Origin::BuiltIn),
            ('\u{10fffd}', Origin::Missing)
        ]
    );
    let p = sample.detailed((64, 16)).expect("a picture");
    assert_eq!((p.width, p.height), (16, 16));
    // the full block in grey; the missing character's box: its edge one
    // pixel in, and paper inside it
    assert_eq!(px(&p, 4, 8), MARK);
    assert_eq!(px(&p, 9, 8), MARK);
    assert_eq!(px(&p, 12, 1), MARK);
    assert_eq!(px(&p, 12, 8), PAPER);
    assert_eq!(px(&p, 8, 8), PAPER);
    // the plain specimen draws the built-in font's glyph in the ink and
    // no box
    let p = sample.picture((64, 16)).expect("a picture");
    assert_eq!(px(&p, 4, 8), INK);
    assert_eq!(px(&p, 9, 8), PAPER);
}

/// The Braille card takes each braille cell from where the console
/// takes Braille: vtium's own dots in the ink with `sprites`, the faces'
/// glyph with `font`, and with `auto` the faces' glyph where a face holds
/// one, here a card set that holds both braille cells, as GNU Unifont
/// does. With no source named, it follows the built-in font's own policy,
/// as the console's font does.
///
/// References:
/// - vtium-settings' key table, `glyph-source-braille`: where the console takes Braille from.
#[test]
fn the_braille_card_takes_braille_from_where_the_console_does() {
    use vtium_font::sprite::{self, Range};
    use vtium_font::{Face, Source};
    use vtium_script_samples::{After, Sentence};
    const DOTS: [Sentence; 1] = [Sentence {
        text: "\u{28ff}\u{2847}",
        english: "",
        source: vtium_script_samples::Source::Vtium,
    }];
    let cell = Cell {
        width: 8,
        height: 16,
    };
    let laid = lay_out_card(
        &DOTS,
        After::Nothing,
        cell,
        (80, 16),
        vtium_term::ClusterWidth::Double,
    );
    assert_eq!((laid.cols, laid.rows), (2, 1));
    // a card set whose braille glyphs fill their cell, so they differ
    // from vtium's dots
    let mut strike = vtium_font::set::StrikeBuilder::new(
        vtium_font::set::PixelFormat::R8,
        cell,
        Style::default(),
    );
    for c in ['\u{28ff}', '\u{2847}'] {
        let g = strike.glyph(vtium_font::Width::Narrow, vec![0xff; 8 * 16]);
        strike.map(c, g);
    }
    let bytes = vtium_font::set::SetBuilder::new("braille")
        .strike(strike)
        .write()
        .expect("the set writes");
    let braille_set = Arc::new(Set::from_bytes(bytes).expect("the set reads"));
    let card = |braille: Option<Source>| {
        let mut sample = builtin_only(cell);
        sample.card_sets = vec![Arc::clone(&braille_set)];
        sample.cards = vec![laid.clone()];
        sample.card_braille = braille;
        sample.cards().remove(0).expect("a picture")
    };
    // each cell's pixels drawn from `glyph` in `ink`
    let drawn = |glyphs: [vtium_font::Glyph; 2], ink: [u8; 3]| {
        let mut want = Vec::new();
        for y in 0..16u32 {
            for glyph in &glyphs {
                for x in 0..8u32 {
                    want.push(over(glyph, x, y, ink, PAPER));
                }
            }
        }
        want
    };
    let pixels = |p: &Picture| -> Vec<[u8; 3]> {
        p.rgba.chunks(4).map(|px| [px[0], px[1], px[2]]).collect()
    };
    let dots = |c: char| sprite::draw(c, 8, 16, sprite::light_line(16)).expect("a sprite");
    let set_face = SetFace::new(Arc::clone(&braille_set), 16).expect("a face");
    let face = |c: char| set_face.draw(&[c], Style::default()).expect("a glyph");
    let sprites = drawn([dots('\u{28ff}'), dots('\u{2847}')], INK);
    // the card set's own glyphs, in the ink, where the built-in font's
    // would draw in the mark's color
    let font = drawn([face('\u{28ff}'), face('\u{2847}')], INK);
    assert_ne!(sprites, font, "the card set's glyphs are vtium's dots");
    assert_eq!(pixels(&card(Some(Source::Sprites))), sprites);
    assert_eq!(pixels(&card(Some(Source::Font))), font);
    // the card set holds both braille characters, so auto takes them from
    // it
    assert_eq!(pixels(&card(Some(Source::Auto))), font);
    // with no source named, the built-in font's own policy decides, and
    // it has vtium draw Braille, as the key table says of no source
    let builtin = vtium_font::set::own::face(cell).expect("the built-in font");
    assert_eq!(
        builtin.sprite_policy().source(Range::Braille),
        Source::Sprites
    );
    assert_eq!(pixels(&card(None)), sprites);
}

/// A row of the screen: `text` in the default colors.
fn plain(text: &str) -> vtium_config_widgets::canvas::Row {
    vec![vtium_config_widgets::canvas::Span {
        text: text.to_owned(),
        style: vtium_config_widgets::color::Style::PLAIN,
        raw: false,
    }]
}

/// A 1024x768 screen of 8x16 cells: a full block in column 3 of row 1,
/// and letters around it, so that glyphs of several shapes are drawn.
/// Its content is 19 columns by 4 rows.
fn sample_shot(max: (u32, u32)) -> Shot {
    let rows = vec![
        plain("vtium ABC xyz 0123"),
        plain("abc\u{2588}defghij"),
        plain("{[(|)]} @#%&"),
        plain("The quick brown fox"),
    ];
    shot((1024, 768), (128, 48), rows, max)
}

/// The picture is the screen at one pixel of the console to one pixel
/// of the picture: where the preview area is smaller than the screen's
/// content, each pixel of the picture is the screen's pixel at the same
/// place, from the screen's top left, and a glyph's ink lands where the
/// console draws it.
#[test]
fn a_picture_of_the_console_shows_its_pixels_one_to_one_from_the_top_left() {
    let cell = Cell {
        width: 8,
        height: 16,
    };
    let sample = builtin_only(cell);
    let whole = sample
        .screen(&sample_shot((1024, 768)))
        .expect("the whole screen");
    let part = sample
        .screen(&sample_shot((100, 40)))
        .expect("the part that fits");
    // the full block in column 3 of row 1 covers pixels 24 to 31
    // across and 16 to 31 down, in the default ink, on the console and
    // in the picture alike
    let ink = [170, 170, 170];
    assert_eq!(px(&whole, 28, 24), ink);
    assert_eq!(px(&part, 28, 24), ink);
    assert_eq!(px(&part, 24, 16), ink);
    assert_eq!(px(&part, 31, 31), ink);
    assert_eq!(px(&part, 32, 24), px(&whole, 32, 24));
    // 100x40 holds 12 columns and 2 rows of the content
    assert_eq!((part.width, part.height), (96, 32));
    // every pixel of the part is the screen's pixel at the same place
    for y in 0..part.height {
        for x in 0..part.width {
            assert_eq!(px(&part, x, y), px(&whole, x, y), "at {x},{y}");
        }
    }
    // the letters have ink: the comparison above is not of paper alone
    let lit = (0..part.height)
        .flat_map(|y| (0..part.width).map(move |x| (x, y)))
        .filter(|&(x, y)| px(&part, x, y) == ink)
        .count();
    assert!(lit > 16 * 8 * 2, "{lit}");
}

/// The picture is sized as the detailed specimen is: whole character
/// cells of the screen's content, as many columns and rows as the
/// preview area holds, and at most [`PICTURE_MAX`]. A bigger cell gives
/// a bigger picture of the same content.
#[test]
fn a_picture_of_the_console_is_whole_cells_of_its_content_and_grows_with_the_cell() {
    let at = |cell: (u32, u32), rows: Vec<vtium_config_widgets::canvas::Row>, max: (u32, u32)| {
        let mut s = shot((4000, 3000), (500, 200), rows, max);
        s.cell = Cell {
            width: cell.0,
            height: cell.1,
        };
        shown(&s)
    };
    let line = || plain(&"x".repeat(60));
    // one character is one cell, whatever room is left
    assert_eq!(at((8, 16), vec![plain("A")], (440, 224)), Ok((8, 16)));
    // the same content at twice the cell is twice the picture
    let three = || vec![plain("abcde"), plain("fg"), plain("hij")];
    assert_eq!(at((8, 16), three(), (440, 224)), Ok((40, 48)));
    assert_eq!(at((16, 32), three(), (440, 224)), Ok((80, 96)));
    // trailing blanks are not content
    assert_eq!(
        at((8, 16), vec![plain("ab   "), plain("")], (440, 224)),
        Ok((16, 16))
    );
    // content larger than the area: the whole cells the area holds
    assert_eq!(at((8, 16), vec![line(); 20], (440, 224)), Ok((440, 224)));
    assert_eq!(at((8, 16), vec![line(); 20], (300, 100)), Ok((296, 96)));
    assert_eq!(at((14, 32), vec![line(); 20], (440, 240)), Ok((434, 224)));
    // never past the cap
    let wide = || plain(&"x".repeat(300));
    assert_eq!(
        at((8, 16), vec![wide(); 100], (4000, 4000)),
        Ok(PICTURE_MAX)
    );
    // the picture drawn has that size
    let cell = Cell {
        width: 8,
        height: 16,
    };
    let p = builtin_only(cell)
        .screen(&shot((1024, 768), (128, 48), three(), (440, 224)))
        .expect("a picture");
    assert_eq!((p.width, p.height), (40, 48));
    assert_eq!(p.rgba.len(), 40 * 48 * 4);
}

/// A shot that fills its frame, as the Looks tab's picture of a look
/// does, is the whole of its `max`: the screen's content from the top
/// left in the palette's colors, and every other pixel the palette's
/// background, never the specimen's grey paper. Where not one character
/// cell fits, there is still no picture.
///
/// References:
/// - ADR-1403 D11, "The tabs' layouts", the Looks bullet's note of 2026-12-02: the picture drawn with the look has the look's own background, not the grey of the font preview.
#[test]
fn a_picture_that_fills_its_frame_is_the_frame_in_the_palette_s_background() {
    let cell = Cell {
        width: 8,
        height: 16,
    };
    let solarized = vtium_term::Palette::named("solarized").expect("solarized");
    let bg = solarized.bg();
    let bg = [bg.r, bg.g, bg.b];
    assert_ne!(bg, PAPER, "the scheme's background is not the paper");
    let mut s = sample_shot((300, 100));
    s.palette = SchemeColors::of(&solarized);
    s.fill = true;
    let p = builtin_only(cell).screen(&s).expect("a picture");
    // the frame's whole 300x100, past the content's 19 columns and 4
    // rows and past the whole cells that fit
    assert_eq!((p.width, p.height), (300, 100));
    assert_eq!(p.rgba.len(), 300 * 100 * 4);
    let fg = solarized.fg();
    // the full block in column 3 of row 1 is in the scheme's foreground
    assert_eq!(px(&p, 28, 24), [fg.r, fg.g, fg.b]);
    // the content's own blanks, the columns and rows past it, and the
    // part cell at the right and bottom edges are the background
    for (x, y) in [(2, 2), (160, 8), (296, 24), (100, 70), (299, 99)] {
        assert_eq!(px(&p, x, y), bg, "at {x},{y}");
    }
    assert!(
        p.rgba.chunks(4).all(|c| c[..3] != PAPER),
        "no pixel is the grey paper"
    );
    // filled or not, the content's pixels are the same
    s.fill = false;
    let cells = builtin_only(cell).screen(&s).expect("whole cells");
    assert_eq!((cells.width, cells.height), (152, 64));
    for y in 0..cells.height {
        for x in 0..cells.width {
            assert_eq!(px(&p, x, y), px(&cells, x, y), "at {x},{y}");
        }
    }
    // less than one cell high is no picture, filled or not
    s.fill = true;
    s.max = (300, 15);
    assert_eq!(
        builtin_only(cell).screen(&s),
        Err(crate::words::NO_LINE_FITS.to_owned())
    );
}

/// Where the preview area is less than one line of text high, or less
/// than one character wide, there is no picture, and the reason says
/// so.
#[test]
fn a_preview_area_smaller_than_one_line_of_text_has_no_picture() {
    let cell = Cell {
        width: 8,
        height: 16,
    };
    let sample = builtin_only(cell);
    let screen = |max: (u32, u32)| sample.screen(&shot((1024, 768), (1, 1), vec![plain("A")], max));
    for max in [(440, 15), (7, 224), (0, 0)] {
        assert_eq!(
            screen(max),
            Err(crate::words::NO_LINE_FITS.to_owned()),
            "{max:?}"
        );
    }
    // one line high and one character wide is enough
    let p = screen((8, 16)).expect("one character");
    assert_eq!((p.width, p.height), (8, 16));
}

#[test]
fn a_request_the_helper_closed_on_gives_the_helpers_failure() {
    let mut stdout = std::io::Cursor::new(failed_frame("boom"));
    let sent = send_or_failure(&mut Closed, &mut stdout, &any_request());
    assert_eq!(sent, Err("boom".to_owned()));
}

#[test]
fn a_request_the_helper_closed_on_without_a_failure_gives_the_writes_error() {
    let mut stdout = std::io::Cursor::new(Vec::new());
    let sent = send_or_failure(&mut Closed, &mut stdout, &any_request());
    assert!(
        matches!(&sent, Err(why) if why.starts_with("the font helper: ")),
        "{sent:?}"
    );
}

/// A PSF2 font of 128 glyphs 8 wide and `height` high, glyph `g` mapping
/// the codepoint `g`, its row `y` the byte `g * 7 + y * 3 + seed`, so
/// each font draws its own glyphs.
fn psf2(height: u32, seed: u32) -> Vec<u8> {
    let mut f = Vec::new();
    for v in [0x864a_b572u32, 0, 32, 1, 128, height, height, 8] {
        f.extend_from_slice(&v.to_le_bytes());
    }
    for g in 0..128u32 {
        for y in 0..height {
            f.push(u8::try_from((g * 7 + y * 3 + seed) % 256).unwrap_or(0));
        }
    }
    for g in 0..128u8 {
        f.extend_from_slice(&[g, 0xff]);
    }
    f
}

// ADR-1202 D14: the detailed specimen's last line draws its
// superscripts and subscripts as the glyph helper's engine made them,
// here from the smaller font a script-source= line names, never as
// another scaler would make them from the normal glyph; and its summary
// names that font
// covers: sgr.script
#[test]
fn the_script_line_draws_the_glyphs_the_engine_made() {
    let dir = Scratch::new("script-line");
    let (big, small) = (dir.join("big.psf"), dir.join("small.psf"));
    std::fs::write(&big, psf2(16, 0)).expect("a font");
    std::fs::write(&small, psf2(8, 101)).expect("a font");
    let frit = FritText {
        name: "t".to_owned(),
        text: format!(
            "source=file:{}\nscript-source=file:{}\n",
            big.display(),
            small.display()
        ),
    };
    let engine = crate::serve::Engine::load(&frit, &crate::serve::Paths::default(), None)
        .expect("the frit loads");
    let cell = Cell {
        width: 8,
        height: 16,
    };
    let mut want: Vec<u32> = script_line().iter().map(|&(c, _)| u32::from(c)).collect();
    want.sort_unstable();
    want.dedup();
    let normal = engine.draw(cell, &want).expect("draws").expect("a set");
    let (mut scripts, mut made) = (Vec::new(), Vec::new());
    for script in [Script::Super, Script::Sub] {
        let variant = Variant {
            style: Style::default(),
            script,
        };
        let (set, how) = engine
            .draw_made(cell, variant, &[0x32], (&[], false))
            .expect("draws");
        let set = Arc::new(Set::from_bytes(set.expect("a set")).expect("reads"));
        scripts.push((script, set));
        made.extend(how.into_iter().map(|(c, how)| (script, c, how)));
    }
    let sample = Sample {
        lines: Vec::new(),
        extra: String::new(),
        cell,
        face_height: 16,
        sets: vec![Arc::new(Set::from_bytes(normal).expect("reads"))],
        view: View::Marked,
        scripts: scripts.clone(),
        made,
        cards: Vec::new(),
        card_sets: Vec::new(),
        card_braille: None,
    };
    let p = sample.detailed(PICTURE_MAX).expect("a picture");
    assert_eq!(p.height, 16, "the script line alone");
    // x2 + y2 = z2 and H2O and CO2: the 2s are cells 1, 6, 11, 16, 23
    for (col, script) in [
        (1u32, Script::Super),
        (6, Script::Super),
        (11, Script::Super),
        (16, Script::Sub),
        (23, Script::Sub),
    ] {
        let face = scripts
            .iter()
            .find(|(s, _)| *s == script)
            .and_then(|(_, set)| SetFace::new(Arc::clone(set), 16))
            .expect("a face");
        let glyph = face
            .draw_variant(
                &['2'],
                Variant {
                    style: Style::default(),
                    script,
                },
            )
            .expect("the engine's glyph");
        for y in 0..16u32 {
            for x in 0..8u32 {
                let at = usize::try_from((y * p.width + col * 8 + x) * 4).unwrap_or(0);
                let lit = glyph.pixel(x, y).is_some_and(|px| px[0] >= 128);
                let want = if lit { INK } else { PAPER };
                assert_eq!(
                    p.rgba[at..at + 3],
                    want,
                    "{script:?} 2 in cell {col} at {x},{y}"
                );
            }
        }
    }
    assert_eq!(
        sample.summary(None).script,
        Some(Made::Named {
            spelling: format!("file:{}", small.display()),
            height: 8,
            multiple: 1,
        })
    );
}

/// A folder under the build's `target/`, which nobody else can write,
/// as the trust rule asks of every folder above a resource, holding
/// the package's amber preset and two color maps.
fn effects_folder(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target")
        .join(format!(
            "vtium-config-preview-{name}-{}",
            std::process::id()
        ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the folder");
    // a resource's path is absolute, with no `..`
    let dir = std::fs::canonicalize(&dir).expect("the folder's path");
    let amber = std::fs::read(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../vtium/install/looks/amber.vtlook"),
    )
    .expect("the amber preset");
    std::fs::write(dir.join("amber.vtlook"), amber).expect("amber");
    // every color to pure red
    let red = "LUT_3D_SIZE 2\n1 0 0\n1 0 0\n1 0 0\n1 0 0\n1 0 0\n1 0 0\n1 0 0\n1 0 0\n";
    std::fs::write(dir.join("red.cube"), red).expect("red");
    std::fs::write(dir.join("broken.cube"), "LUT_3D_SIZE 2\n1 0\n").expect("broken");
    dir
}

/// A picture of a white, a grey and a blue pixel.
fn three_pixels() -> Picture {
    Picture {
        width: 3,
        height: 1,
        rgba: vec![255, 255, 255, 255, 128, 128, 128, 255, 0, 0, 255, 255],
    }
}

fn euid() -> u32 {
    rustix::process::geteuid().as_raw()
}

fn draw(dir: &std::path::Path, filter: Filter, active: &[&str]) -> (Picture, Outcome) {
    let mut picture = three_pixels();
    let outcome = draw_at(dir, filter, active, &mut picture, GlAt::Machine);
    (picture, outcome)
}

/// Draws `picture` through `filter` from `dir`, its `.cube` files and the
/// shader files of `dir/shaders`, the package's folder, with the files
/// `active` names active, on a GL context opened `at`.
fn draw_at(
    dir: &std::path::Path,
    filter: Filter,
    active: &[&str],
    picture: &mut Picture,
    at: GlAt,
) -> Outcome {
    let filtered = Filtered {
        filter,
        active: active.iter().map(|n| dir.join(n)).collect(),
        shaders: vec![dir.join("shaders")],
    };
    through_at(
        picture,
        &filtered,
        dir,
        &vtium_settings::Trust::running_as(euid()),
        vtium_settings::cullet::Rule::running_as(euid()),
        at,
    )
}

/// The package's five shader files, as the active list names them.
const SHADERS: [&str; 5] = [
    "shaders/scanlines.vtshader",
    "shaders/sharpen.vtshader",
    "shaders/mask.vtshader",
    "shaders/curvature.vtshader",
    "shaders/glow.vtshader",
];

/// [`effects_folder`] with the package's shader files in `shaders/` and
/// each vtlook of `looks`, a name and its text.
fn spatial_folder(name: &str, looks: &[(&str, &str)]) -> PathBuf {
    let dir = effects_folder(name);
    let package = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../vtium/install/shaders");
    std::fs::create_dir_all(dir.join("shaders")).expect("the shader folder");
    for file in SHADERS {
        let name = file.trim_start_matches("shaders/");
        std::fs::copy(package.join(name), dir.join(file)).expect("a shader");
    }
    for (name, text) in looks {
        std::fs::write(dir.join(format!("{name}.vtlook")), text).expect("a vtlook");
    }
    dir
}

/// A picture of 24 by 18 pixels in blocks of 3 by 3, white, grey and
/// blue in turn.
fn blocks() -> Picture {
    let mut rgba = Vec::new();
    for y in 0..18u32 {
        for x in 0..24u32 {
            rgba.extend(match (x / 3 + y / 3) % 3 {
                0 => [255, 255, 255, 255],
                1 => [128, 128, 128, 255],
                _ => [0, 0, 255, 255],
            });
        }
    }
    Picture {
        width: 24,
        height: 18,
        rgba,
    }
}

fn vtlook(dir: &std::path::Path, name: &str) -> Filter {
    Filter::Vtlook {
        name: name.to_owned(),
        file: dir.join(format!("{name}.vtlook")),
    }
}

/// The largest difference between two pictures' channels.
fn worst(a: &Picture, b: &Picture) -> u8 {
    a.rgba
        .iter()
        .zip(&b.rgba)
        .map(|(x, y)| x.abs_diff(*y))
        .max()
        .unwrap_or(0)
}

/// The vtlooks the tests of the spatial filters draw through: a tint
/// alone, the tint with curvature and scanlines, the tint with scanlines,
/// and the tint with crt, which has no shader file, and scanlines.
const TINT: &str = "version = 1\n[color tint]\ncolor = 255,176,0\namount = 0.5\n";
const CRTISH: &str = "version = 1\n[spatial curvature]\nhorizontal = 0.1\nvertical = 0.1\n[spatial scanlines]\nperiod = 3\nstrength = 0.5\n[color tint]\ncolor = 255,176,0\namount = 0.5\n";
const LINES: &str = "version = 1\n[spatial scanlines]\nperiod = 3\nstrength = 0.5\n[color tint]\ncolor = 255,176,0\namount = 0.5\n";
const WITH_CRT: &str =
    "version = 1\n[spatial crt]\n[spatial scanlines]\nperiod = 3\nstrength = 0.5\n";

// A vtlook with spatial filters draws through the GPU pipeline on
// llvmpipe: curvature bends the blocks and scanlines darken every third
// row, so its pixels differ from the tint's alone, and the outcome says
// the picture shows the vtlook whole. Each pixel keeps its alpha.
#[test]
fn a_spatial_vtlook_draws_through_the_gpu_pipeline_on_llvmpipe() {
    let dir = spatial_folder("gpu", &[("tinted", TINT), ("crtish", CRTISH)]);
    let mut tinted = blocks();
    let outcome = draw_at(
        &dir,
        vtlook(&dir, "tinted"),
        &SHADERS,
        &mut tinted,
        GlAt::Software,
    );
    assert_eq!(outcome, Outcome::Applied);
    assert_ne!(tinted, blocks());
    let mut crtish = blocks();
    let outcome = draw_at(
        &dir,
        vtlook(&dir, "crtish"),
        &SHADERS,
        &mut crtish,
        GlAt::Software,
    );
    assert_eq!(outcome, Outcome::Applied);
    assert!(
        worst(&crtish, &tinted) > 32,
        "the spatial filters changed too little"
    );
    // a row that scanlines darkens is darker than the tint's alone, in the
    // middle of the picture where curvature moves the least
    let at = |p: &Picture, x: u32, y: u32| {
        let i = usize::try_from((y * p.width + x) * 4).expect("an index");
        u32::from(p.rgba[i]) + u32::from(p.rgba[i + 1]) + u32::from(p.rgba[i + 2])
    };
    assert!(at(&crtish, 12, 8) < at(&tinted, 12, 8));
    assert!(crtish.rgba.as_chunks::<4>().0.iter().all(|px| px[3] == 255));
    let _ = std::fs::remove_dir_all(&dir);
}

// Where no GL context opens, the picture is what the CPU path draws:
// scanlines and the tint, the same bytes the GPU draws for the same
// filters, and never a blank picture. The outcome names curvature,
// which only the GPU path draws, as left out because no GPU works here.
#[test]
fn with_no_gl_context_the_picture_is_the_cpu_path_s() {
    let dir = spatial_folder("cpu", &[("crtish", CRTISH), ("lines", LINES)]);
    let mut cpu = blocks();
    let outcome = draw_at(
        &dir,
        vtlook(&dir, "crtish"),
        &SHADERS,
        &mut cpu,
        GlAt::Nowhere,
    );
    assert_eq!(
        outcome,
        Outcome::LeftOut {
            left_out: vec!["curvature".to_owned()],
            no_gpu: true
        }
    );
    assert!(cpu.rgba.iter().any(|&c| c > 0), "a blank picture");
    let mut gpu = blocks();
    let outcome = draw_at(
        &dir,
        vtlook(&dir, "lines"),
        &SHADERS,
        &mut gpu,
        GlAt::Software,
    );
    assert_eq!(outcome, Outcome::Applied);
    assert_eq!(worst(&cpu, &gpu), 0, "levels off");
    // the CPU path draws every filter of lines, so it says nothing left out
    let mut lines = blocks();
    let outcome = draw_at(
        &dir,
        vtlook(&dir, "lines"),
        &SHADERS,
        &mut lines,
        GlAt::Nowhere,
    );
    assert_eq!(outcome, Outcome::Applied);
    assert_eq!(lines, cpu);
    let _ = std::fs::remove_dir_all(&dir);
}

// The CPU path's picture works a channel out with GL's arithmetic, as the
// console's CPU path does. White under a scanline at strength 0.3 is
// 255 × 0.7 = 178.5 in 32-bit floats, and a half goes to the even level,
// 178. A channel of 30 under a scanline at 0.35 is 19.5 when the byte is
// read through the float nearest 1/255, which rounds to 20, and just under
// 19.5 when the byte is divided by 255, which rounds to 19.
#[test]
fn the_cpu_path_s_picture_reads_and_rounds_a_channel_as_gl_does() {
    let at = |strength: &str| {
        format!("version = 1\n[spatial scanlines]\nperiod = 3\nstrength = {strength}\n")
    };
    let dir = spatial_folder("tie", &[("tie", &at("0.3")), ("read", &at("0.35"))]);
    // one column of white and one of 30, three rows, so row 2 is a scanline
    let column = || Picture {
        width: 2,
        height: 3,
        rgba: [[255, 255, 255, 255], [30, 30, 30, 255]].repeat(3).concat(),
    };
    let mut tie = column();
    let outcome = draw_at(&dir, vtlook(&dir, "tie"), &SHADERS, &mut tie, GlAt::Nowhere);
    assert_eq!(outcome, Outcome::Applied);
    assert_eq!(px(&tie, 0, 0), [255; 3], "a row that is not a scanline");
    assert_eq!(px(&tie, 0, 2), [178; 3], "255 × 0.7 on the half");
    let mut read = column();
    let outcome = draw_at(
        &dir,
        vtlook(&dir, "read"),
        &SHADERS,
        &mut read,
        GlAt::Nowhere,
    );
    assert_eq!(outcome, Outcome::Applied);
    assert_eq!(px(&read, 1, 2), [20; 3], "30 × 0.65 read as GL reads it");
    let _ = std::fs::remove_dir_all(&dir);
}

// crt has no shader file: a vtlook that names it reads, vtium declares
// it, and the picture leaves it out, on the GPU and on the CPU path,
// while it draws the rest. A shader file that is installed and not active
// is an error of the vtlook that names the file, so with no active shader
// the picture is not drawn.
#[test]
fn crt_reads_as_declared_and_the_picture_leaves_it_out() {
    let dir = spatial_folder("crt", &[("with-crt", WITH_CRT)]);
    let crt = || vec!["crt".to_owned()];
    let mut gpu = blocks();
    let outcome = draw_at(
        &dir,
        vtlook(&dir, "with-crt"),
        &SHADERS,
        &mut gpu,
        GlAt::Software,
    );
    assert_eq!(
        outcome,
        Outcome::LeftOut {
            left_out: crt(),
            no_gpu: false
        }
    );
    assert_ne!(gpu, blocks());
    let mut cpu = blocks();
    let outcome = draw_at(
        &dir,
        vtlook(&dir, "with-crt"),
        &SHADERS,
        &mut cpu,
        GlAt::Nowhere,
    );
    assert_eq!(
        outcome,
        Outcome::LeftOut {
            left_out: crt(),
            no_gpu: false
        }
    );
    assert_eq!(worst(&cpu, &gpu), 0, "levels off");
    let mut none = blocks();
    let outcome = draw_at(
        &dir,
        vtlook(&dir, "with-crt"),
        &[],
        &mut none,
        GlAt::Software,
    );
    let inactive = dir.join("shaders/scanlines.vtshader");
    assert!(
        matches!(&outcome, Outcome::Failed(why) if why.contains(&format!("{}, because the file is installed but not active", inactive.display()))),
        "{outcome:?}"
    );
    assert_eq!(none, blocks());
    let _ = std::fs::remove_dir_all(&dir);
}

/// A stand-in for the shader `roll`, which reads the time: a band of four
/// brighter rows that rolls down the picture, at rows 0 to 3 at time 0.
const ROLL: &str = "#pragma vtium shader 1\n#pragma vtium help \"A band of brighter rows rolls down the picture.\"\n#pragma vtium license MIT\n#pragma vtium reach 0\n#pragma vtium reads 1\n#pragma vtium time\n#pragma vtium param speed number 0 1000 60 \"Rows the band moves each second.\"\n\nvec4 apply(vec2 at) {\n    vec4 c = SPATIAL_IN(at);\n    if (mod(at.y - vtTime * speed, 64.0) < 4.0) c.rgb = min(c.rgb * 1.2 + 0.05, 1.0);\n    return c;\n}\n";

// The picture of a vtlook that holds a shader that reads the time draws
// on the GPU pipeline at time 0, the picture the console draws with its
// clock stopped: the band of roll brightens the rows at the top, so the
// picture is not the built-in vtlook's, and the outcome says the picture
// shows the vtlook whole.
#[test]
fn a_vtlook_that_reads_the_time_draws_its_picture_at_time_0() {
    let dir = spatial_folder(
        "roll",
        &[("rolling", "version = 1\n[spatial roll]\nspeed = 60\n")],
    );
    std::fs::write(dir.join("shaders/roll.vtshader"), ROLL).expect("the shader");
    let mut active: Vec<&str> = SHADERS.to_vec();
    active.push("shaders/roll.vtshader");
    let mut rolling = blocks();
    let outcome = draw_at(
        &dir,
        vtlook(&dir, "rolling"),
        &active,
        &mut rolling,
        GlAt::Software,
    );
    assert_eq!(outcome, Outcome::Applied);
    assert_ne!(rolling, blocks(), "the picture is the built-in vtlook's");
    // the band covers rows 0 to 3 at time 0 and leaves the rows under it
    let row = |p: &Picture, y: u32| {
        let w = usize::try_from(p.width * 4).expect("a width");
        let at = usize::try_from(y).expect("a row") * w;
        p.rgba[at..at + w].to_vec()
    };
    let off = |y| {
        row(&rolling, y)
            .iter()
            .zip(row(&blocks(), y))
            .map(|(a, b)| a.abs_diff(b))
            .max()
            .unwrap_or(0)
    };
    assert!(off(1) > 8, "row 1 is {} levels off", off(1));
    assert!(off(9) <= 1, "row 9 is {} levels off", off(9));
    let _ = std::fs::remove_dir_all(&dir);
}

// The picture through an effect is drawn in vtium-config's own process.
// The font helper runs sandboxed with no access to a GPU, and draws only
// the picture without the effect: its sources name no GL context, no
// GPU pipeline and no effect's drawing, and its manifest asks no crate
// for its `gpu` feature.
#[test]
fn the_effect_is_drawn_in_vtium_config_s_process_never_in_the_font_helper() {
    let helper = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../vtium-font-helper");
    let manifest = std::fs::read_to_string(helper.join("Cargo.toml")).expect("the manifest");
    assert!(
        !manifest.contains("\"gpu\""),
        "the font helper asks for a GPU feature"
    );
    assert!(
        !manifest.contains("vtium-gpu"),
        "the font helper depends on the GPU path's adapter"
    );
    let mut dirs = vec![helper.join("src")];
    let mut files = 0usize;
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).expect("a source folder") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                dirs.push(path);
                continue;
            }
            if path.extension().is_none_or(|e| e != "rs") {
                continue;
            }
            files += 1;
            let text = std::fs::read_to_string(&path).expect("a source file");
            for name in [
                "gpu::",
                "vtium_gpu",
                "PlatformGl",
                "Context::software",
                "on_render_node",
                "Pipeline",
                "through_at",
                "drawn_through",
            ] {
                assert!(!text.contains(name), "{} names {name}", path.display());
            }
        }
    }
    assert!(files > 10, "the font helper's sources were not found");
}

// The amber preset turns the picture amber: white and grey lose most
// of their blue and keep more red than green, the order of amber's
// 255,176,0, and each pixel keeps its alpha.
#[test]
fn the_amber_preset_turns_the_picture_amber() {
    let dir = effects_folder("amber");
    let (picture, outcome) = draw(
        &dir,
        Filter::Vtlook {
            name: "amber".to_owned(),
            file: dir.join("amber.vtlook"),
        },
        &[],
    );
    assert_eq!(outcome, Outcome::Applied);
    let px = |i: usize| <[u8; 4]>::try_from(&picture.rgba[i * 4..i * 4 + 4]).expect("a pixel");
    for i in [0, 1] {
        let [r, g, b, a] = px(i);
        assert!(r > g && g > b, "pixel {i}: {:?}", px(i));
        assert!(b < 40, "pixel {i}: {:?}", px(i));
        assert_eq!(a, 255);
    }
    assert_ne!(picture, three_pixels());
    let _ = std::fs::remove_dir_all(&dir);
}

// A color map the draft holds active draws the picture through its
// table. One the draft does not hold active counts as missing, as the
// console's gate treats it, so the picture stays as it is and the
// outcome says why; so does one whose lines do not read as a table.
#[test]
fn a_color_map_draws_only_when_the_draft_holds_it_active() {
    let dir = effects_folder("cube");
    let (picture, outcome) = draw(&dir, Filter::Cube(dir.join("red.cube")), &["red.cube"]);
    assert_eq!(outcome, Outcome::Applied);
    for px in picture.rgba.as_chunks::<4>().0 {
        assert_eq!(*px, [255, 0, 0, 255]);
    }
    let (picture, outcome) = draw(&dir, Filter::Cube(dir.join("red.cube")), &[]);
    assert_eq!(picture, three_pixels());
    assert!(
        matches!(&outcome, Outcome::Failed(why) if why.contains("the file is not active")),
        "{outcome:?}"
    );
    let (picture, outcome) = draw(
        &dir,
        Filter::Cube(dir.join("broken.cube")),
        &["broken.cube"],
    );
    assert_eq!(picture, three_pixels());
    assert!(matches!(outcome, Outcome::Failed(_)), "{outcome:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_look_renders_each_style_of_the_same_letter() {
    let rows =
        [(false, false), (true, false), (false, true), (true, true)].map(|(bold, italic)| {
            let mut line = plain("A");
            for span in &mut line {
                span.style.bold = bold;
                span.style.italic = italic;
            }
            line
        });
    let shot = shot((8, 64), (1, 4), rows.to_vec(), (8, 64));
    let image = builtin_only(shot.cell).screen(&shot).expect("preview");
    let styles = image
        .rgba
        .as_chunks::<{ 8 * 16 * 4 }>()
        .0
        .iter()
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(styles.len(), 4);
}

#[test]
fn the_look_leaves_two_cells_for_an_emoji_or_cjk_character() {
    for text in ["😀█", "漢█"] {
        let shot = shot((32, 16), (4, 1), vec![plain(text)], (32, 16));
        let sample = builtin_only(shot.cell);
        let image = sample.screen(&shot).expect("preview");
        assert_eq!(image.width, 24);
        assert_ne!(px(&image, 20, 8), [0, 0, 0]);
    }
}
