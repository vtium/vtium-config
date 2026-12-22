//! SAUCE revision 00.5, Character / ANSi.
//! <https://www.acid.org/info/sauce/sauce.htm>
use super::{Grid, paint, terminal, words};
use std::io::Write;
use vtium_term::{Age, Glyph, Rgb};

fn finish(mut out: Vec<u8>, grid: Grid, hybrid: bool) -> Vec<u8> {
    let (w, h) = grid.size();
    let mut record = [0u8; 128];
    record[..7].copy_from_slice(b"SAUCE00");
    record[7..82].fill(b' ');
    record[7..7 + words::TITLE.len()].copy_from_slice(words::TITLE);
    record[62..67].copy_from_slice(b"vtium");
    record[82..90].copy_from_slice(b"20261220");
    record[90..94].copy_from_slice(&(out.len() as u32).to_le_bytes());
    record[94..100].copy_from_slice(&[1, 1, w as u8, 0, h as u8, 0]);
    out.push(26);
    if hybrid {
        // SAUCE has no UTF-8 flag. Identify the extension explicitly.
        record[104] = 1;
        record[106..117].copy_from_slice(b"Cullet Mono"); // not on screen: font name in SAUCE
        out.extend_from_slice(b"COMNT");
        out.extend_from_slice(words::COMMENT);
        out.resize(out.len() + 64 - words::COMMENT.len(), b' ');
    } else {
        // iCE backgrounds, eight-pixel spacing and square pixels.
        record[105] = 0x13;
        record[106..113].copy_from_slice(b"IBM VGA"); // not on screen: font name in SAUCE
    }
    out.extend_from_slice(&record);
    out
}

pub(super) fn hybrid(grid: Grid, n: usize, turn: bool) -> Vec<u8> {
    finish(grid.frame(n, turn), grid, true)
}

fn vga(rgb: Rgb) -> u8 {
    (0..16u8)
        .min_by_key(|&index| {
            let base = if index >= 8 { 85 } else { 0 };
            [rgb.r, rgb.g, rgb.b]
                .into_iter()
                .zip([1, 2, 4])
                .map(|(v, bit)| {
                    let component = if index == 3 && bit == 2 {
                        85
                    } else {
                        base + if index & bit == 0 { 0 } else { 170 }
                    };
                    (i32::from(v) - component).pow(2)
                })
                .sum::<i32>()
        })
        .unwrap()
}

pub(super) fn classic(grid: Grid) -> Vec<u8> {
    let (w, h) = grid.size();
    let top = 17 * w / 80;
    let term = terminal(w, h, &paint(w, 49, false));
    let view = term.screen().frame(term.palette(), Age::NEVER);
    let mut out = Vec::new();
    let mut ink = None;
    for row in 0..top {
        for c in view.cells(row) {
            let (fg, bg) = (vga(c.fg), vga(c.bg));
            if ink != Some((fg, bg)) {
                out.extend_from_slice(b"\x1b[0");
                if fg >= 8 {
                    out.extend_from_slice(b";1");
                }
                if bg >= 8 {
                    out.extend_from_slice(b";5");
                }
                write!(out, ";{};{}m", 30 + fg % 8, 40 + bg % 8).unwrap();
                ink = Some((fg, bg));
            }
            out.push(match c.glyph {
                Glyph::Char('▀') => 223,
                Glyph::Char('─') => 196,
                Glyph::Char('╲') => b'\\',
                Glyph::Char('◆') => 254,
                _ => b' ',
            });
        }
    }
    // Use complete phrases from the artwork whose letters fit CP437.
    let pairs = [(0, 8), (19, 24), (18, 26), (22, 29), (37, 38)];
    let first = top + (h - top - pairs.len()).div_ceil(2);
    for row in top..h {
        out.extend_from_slice(b"\x1b[0;36m");
        let mut line = vec![b' '; w];
        if row == top || row == h - 1 {
            line[3..w - 3].fill(196);
        } else if let Some(&(l, r)) = row.checked_sub(first).and_then(|i| pairs.get(i)) {
            let left = words::VOICES[l].as_bytes();
            let right = words::VOICES[r].as_bytes();
            let center = w / 2;
            line[center - 2 - left.len()..center - 2].copy_from_slice(left);
            line[center] = 254;
            line[center + 3..center + 3 + right.len()].copy_from_slice(right);
        }
        out.extend_from_slice(&line);
    }
    out.extend_from_slice(b"\x1b[0m");
    finish(out, grid, false)
}
