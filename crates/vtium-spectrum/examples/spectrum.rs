//! Render the same grid with the Cullet Mono chain from a default install.
use std::io::{self, Write};
use vtium_render::{Canvas, Config, DrawState, Renderer};
use vtium_specimens::{draw, fonts, png, profiles};
use vtium_spectrum::{FRAMES, Grid, PAGES};
use vtium_term::Age;
fn face(grid: Grid) -> Result<vtium_font::Font<draw::CardFace>, String> {
    let (w, rows) = grid.size();
    let mut shown = Vec::new();
    for page in 0..PAGES {
        let term = draw::grid_terminal(w, rows, &grid.frame(page * FRAMES + 20, false))?;
        vtium::deferred::read_shown(
            &term.screen().frame(term.palette(), Age::NEVER),
            &mut shown,
            false,
        );
    }
    vtium::deferred::settle(&mut shown);
    let clusters: Vec<_> = shown
        .iter()
        .filter(|s| !s.clusters.is_empty())
        .map(|s| {
            (
                s.variant.style,
                s.clusters
                    .iter()
                    .map(|k| k.iter().map(|&c| u32::from(c)).collect())
                    .collect(),
            )
        })
        .collect();
    let profile = profiles::profile("1366x768").ok_or("Missing Cullet Mono profile")?;
    let (cw, ch) = profile.cell;

    let glyphs = fonts::default_install(
        &fonts::cache_dir(),
        &[(
            "cullet-mono",
            ch,
            vtium_font::Cell {
                width: cw,
                height: ch,
            },
        )],
        &clusters,
    )?;
    let unused = Err(draw::Absent::JudgedBy("Cullet Mono only"));
    let sources = draw::Sources {
        default: Ok(glyphs),
        desktop: unused.clone(),
        tiny5: unused,
    };
    draw::font(profile, &sources)
}

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let still = match args.next().as_deref() {
        Some("png") => true,
        Some("rgb") => false,
        _ => return Err("Choose png or rgb".into()),
    };
    let grid = match args.next().as_deref() {
        Some("80") => Grid::Compact,
        Some("160") => Grid::Large,
        _ => return Err("Choose 80 or 160".into()),
    };
    let turn = args.next().is_some_and(|a| a == "turn");
    if std::io::IsTerminal::is_terminal(&io::stdout()) {
        return Err("Redirect the image to a file".into());
    }
    let (w, rows) = grid.size();
    let font = face(grid)?;
    let width = w as u32 * font.cell().width;
    let height = rows as u32 * font.cell().height;
    let mut renderer = Renderer::new(font, width, height, Config::default());
    let mut canvas = Canvas::new(width, height, 0);
    let mut out = io::stdout().lock();
    for n in 0..if still { 1 } else { FRAMES * PAGES } {
        let tick = if still {
            49
        } else {
            (n + 10) % (FRAMES * PAGES)
        };
        let mut term = draw::grid_terminal(w, rows, &grid.frame(tick, turn))?;
        term.input(b"\x1b[?25l");
        let view = term.screen().frame(term.palette(), Age::NEVER);
        renderer.draw(
            &view,
            &mut canvas,
            0,
            &DrawState {
                background: term.blank_background(),
                ..DrawState::default()
            },
        );
        let rgb: Vec<_> = canvas
            .pixels()
            .iter()
            .flat_map(|&p| [(p >> 16) as u8, (p >> 8) as u8, p as u8])
            .collect();
        let data = if still {
            png::encode(&draw::Image { width, height, rgb })
        } else {
            rgb
        };
        out.write_all(&data).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Check the installed font chain and the actual ink on the canvas. A
/// missing glyph can paint a visible box, so either check alone can miss it.
#[test]
#[ignore = "make specimens-fonts, in vtium's repository, supplies the pinned fonts"]
fn spectrum_captions_have_glyphs_and_ink() {
    use vtium_term::Glyph;
    for grid in [Grid::Compact, Grid::Large] {
        let (w, h) = grid.size();
        let font = face(grid).unwrap();
        let scale = w / 80;
        let (cw, ch) = (font.cell().width as usize, font.cell().height as usize);
        assert_eq!((cw, ch), (8, 19));
        let (width, height) = ((w * cw) as u32, (h * ch) as u32);
        let mut renderer = Renderer::new(font.clone(), width, height, Config::default());
        let first = if scale == 1 { 19 } else { 37 };
        for page in 0..PAGES {
            let data = grid.frame(page * FRAMES + 49, false);
            let mut term = draw::grid_terminal(w, h, &data).unwrap();
            term.input(b"\x1b[?25l");
            let view = term.screen().frame(term.palette(), Age::NEVER);
            let mut canvas = Canvas::new(width, height, 0);
            renderer.draw(
                &view,
                &mut canvas,
                0,
                &DrawState {
                    background: term.blank_background(),
                    ..DrawState::default()
                },
            );
            for row in (first..first + 5 * scale).step_by(scale).chain([h - 1]) {
                let size = if row == h - 1 { 1 } else { scale };
                let mut count = 0;
                for (col, cell) in view.cells(row).take(w / size).enumerate() {
                    let c = match cell.glyph {
                        Glyph::Empty | Glyph::Char(' ') => continue,
                        Glyph::Char(c) => c,
                        Glyph::Cluster(s) => s.chars().next().unwrap(),
                    };
                    assert!(font.has_glyph(c), "missing {c} on page {page}");
                    let x = col * cw * size;
                    let y = row * ch;
                    let span = usize::from(cell.width.columns()) * cw * size;
                    let has_ink = canvas
                        .pixels()
                        .chunks_exact(width as usize)
                        .skip(y)
                        .take(ch * size)
                        .any(|line| line[x..x + span].iter().any(|px| px & 0xffffff != 0x050d1d));
                    assert!(has_ink, "blank {c} on page {page}, row {row} column {col}");
                    count += 1;
                }
                assert!(count > 10, "empty row {row} on page {page}");
            }
        }
    }
}
