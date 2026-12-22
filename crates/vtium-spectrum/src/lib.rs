//! A VTium console greeting. Choose a [Grid] and ask for a [Grid::frame]. The same stream feeds the live console and
//! the in-memory preview. Each caption is UTF-8 text in ordinary cells.
//!
//! References:
//! - ADR-1204 D2: Cullet Mono and its fallback layers.
//! - ADR-1004 D6: joining Arabic letters when the display reads the grid.
#![forbid(unsafe_code)]
mod gem;
mod sauce;
#[cfg(test)]
mod tests;
mod words;
use std::f32::consts::TAU;
use std::io::Write;
use vtium_term::{Terminal, WidthMethod};

/// Number of frames per caption page, paced at 80 ms each.
pub const FRAMES: usize = 96;
const PER_PAGE: usize = 10;
/// Number of pages in one complete cycle.
pub const PAGES: usize = words::VOICES.len() / PER_PAGE;
const JEWEL: &str = "  ◆  ";
type Color = [f32; 3];
fn mix(a: Color, b: Color, k: f32) -> Color {
    std::array::from_fn(|i| a[i] + k * (b[i] - a[i]))
}
fn spectrum(t: f32) -> Color {
    const HUES: [Color; 8] = [
        [255., 89., 128.],
        [255., 157., 78.],
        [255., 218., 104.],
        [102., 235., 150.],
        [42., 228., 224.],
        [68., 168., 255.],
        [157., 134., 255.],
        [255., 103., 201.],
    ];
    let v = t.clamp(0., 1.) * 6.9999;
    let i = v as usize;
    mix(HUES[i], HUES[i + 1], v.fract())
}

fn terminal(cols: usize, rows: usize, bytes: &[u8]) -> Terminal {
    let mut t = Terminal::new(cols, rows, 0);
    t.screen_mut().set_width_method(WidthMethod::Unicode);
    assert_eq!(t.input(bytes), bytes.len());
    t
}
fn cells(s: &str) -> usize {
    terminal(256, 1, s.as_bytes()).screen().cursor().0
}
fn caption(page: usize) -> &'static [&'static str] {
    &words::VOICES[page * PER_PAGE..(page + 1) * PER_PAGE]
}

// A bright pen and the short tail that remains after the beam passes.
fn phosphor(distance: f32) -> f32 {
    if distance < 0. {
        (1. + distance / 1.6).max(0.)
    } else {
        (-distance / 5.).exp()
    }
}

const LETTERS: [[u8; 7]; 5] = [
    [
        0b1100011, 0b1100011, 0b1100011, 0b1100011, 0b0110110, 0b0111110, 0b0011100,
    ],
    [127, 127, 28, 28, 28, 28, 28],
    [62, 62, 28, 28, 28, 62, 62],
    [99, 99, 99, 99, 99, 127, 62],
    [99, 119, 127, 127, 107, 99, 99],
];

fn logo(x: f32, y: f32) -> bool {
    if !(0.0..39.).contains(&x) || !(0.0..7.).contains(&y) {
        return false;
    }
    let col = x as usize;
    col % 8 < 7 && LETTERS[col / 8][y as usize] & (64 >> (col % 8)) != 0
}
fn art(x: f32, y: f32, phase: f32, stone: &gem::Stone) -> Color {
    let dx = x - 18.2;
    let dy = (y - 16.8) * 1.1875;
    let radius = dx.hypot(dy);
    let mut c = mix(
        [4., 8., 23.],
        [20., 76., 119.],
        (-radius * radius / 300.).exp(),
    );
    let seed = (x.floor() as u32 * 123457 + y.floor() as u32 * 786433).wrapping_mul(223288479);
    if seed % 97 == 1 {
        c = [115., 190., 255.].map(|v| v * (0.36 + 0.24 * (phase + (seed % 29) as f32).cos()));
    }
    let head = phase / TAU * 126. - 10.;
    let shine = phosphor(head - x - y * 0.38);
    if dx < 0. {
        let beam = (1. - (dy + 0.24 * dx).abs()).max(0.);
        for j in &mut c {
            *j += beam * (116. + 130. * shine);
        }
    }
    if radius < 17.8
        && let Some(col) = stone.sample(dx / 14., -dy / 14.)
    {
        c = mix(col, [201., 255., 255.], 0.62 * shine);
    }
    let py = (y - 5.) / 2.;
    let px = x - 37.5 + (py - 3.5) * 0.25;
    if logo(px, py) {
        let tint = spectrum((px / 39. + 0.16 * py / 7.).clamp(0., 1.));
        let glint = shine;
        let edge = if !logo(px - 0.48, py - 0.5) { 0.48 } else { 0. };
        let base = mix([173., 249., 255.], tint, 0.05 + 0.69 * (py / 7.).powi(2));
        c = mix(base, [255.; 3], (edge + glint).min(1.));
        if py > 3.4 + 0.4 * ((px / 4.).floor() % 3.) {
            c = c.map(|v| v * 0.82);
        }
    } else if logo(px - 0.8, py - 0.85) {
        c = [20., 54., 89.];
    }
    for (i, (sx, sy)) in [(8., 8.), (26., 26.), (75., 4.)].iter().enumerate() {
        let (a, b) = ((x - sx).abs(), (y - sy).abs());
        let light = (1. - a.min(b) * 1.7 - a.max(b) * 0.25).max(0.)
            * (0.38 + 0.62 * (phase + i as f32 * 2.).cos().max(0.));
        for v in &mut c {
            *v += light * 245.;
        }
    }
    c
}
fn color(out: &mut Vec<u8>, fg: bool, rgb: Color) {
    let [r, g, b] = rgb.map(|x| x.round() as u8);
    write!(out, "\x1b[{};2;{r};{g};{b}m", if fg { 38 } else { 48 }).unwrap();
}
// Traces leave the glass at different heights, turn through 45 degrees
// and end under the name. Their centers are glyphs one pixel thick.
fn trace(out: &mut Vec<u8>, x: usize, y: usize, w: usize, phase: f32) -> bool {
    let scale = w / 80;
    let s = scale as f32;
    let px = x as f32 / s;
    if px < 30. || y < 10 * scale || y >= 16 * scale {
        return false;
    }
    let paths = if scale == 1 { 5 } else { 7 };
    let first = if scale == 1 { 11 } else { 22 };
    let mut glow = [4., 8., 23.];
    let mut stroke = None;
    for i in 0..paths {
        let k = i as f32 / (paths - 1) as f32;
        let end = [71, 76, 67, 74, 62, 70, 57][i] * scale;
        let bend = (40. - 6. * k) * s;
        let line = first + i;
        let rise = (bend - x as f32).clamp(0., 4. * s) as usize;
        let row = line - rise;
        if row < 10 * scale || x > end {
            continue;
        }
        let d = y.abs_diff(row) as f32;
        let hue = spectrum(k);
        let beam = phosphor(phase / TAU * 126. - 10. - px - 8. - k * 13.);
        let light = 0.56 + beam;
        for j in 0..3 {
            glow[j] += hue[j] * light * 0.24 * (-d * 1.35).exp();
        }
        if d == 0. {
            let ch = if x == end {
                "◆"
            } else if rise > 0 && rise < 4 * scale {
                "╲"
            } else {
                "─"
            };
            let ink = mix(hue.map(|v| v * (0.66 + 0.5 * beam)), [255.; 3], beam * 0.73);
            stroke = Some((ch, ink));
        }
    }
    if let Some((ch, ink)) = stroke {
        color(out, false, glow);
        color(out, true, ink);
        out.extend_from_slice(ch.as_bytes());
        return true;
    }
    false
}
fn paint(w: usize, n: usize, turn: bool) -> Vec<u8> {
    let phase = TAU * (n % FRAMES) as f32 / FRAMES as f32;
    let stone = gem::Stone::new(-0.34 + if turn { phase } else { 0. });
    let s = w as f32 / 80.;
    let mut out = Vec::new();
    for y in 0..17 * w / 80 {
        write!(out, "\x1b[{};1H", y + 1).unwrap();
        for x in 0..w {
            if trace(&mut out, x, y, w, phase) {
                continue;
            }
            for k in 0..2 {
                let mut rgb = [0.; 3];
                for i in 0..4 {
                    let a = (x as f32 + 0.25 + 0.5 * (i % 2) as f32) / s;
                    let b = ((y * 2 + k) as f32 + 0.25 + 0.5 * (i / 2) as f32) / s;
                    let sample = art(a, b, phase, &stone);
                    for j in 0..3 {
                        rgb[j] += sample[j] * 0.25;
                    }
                }
                color(&mut out, k == 0, rgb);
            }
            out.extend_from_slice("▀".as_bytes());
        }
    }
    out.extend_from_slice(b"\x1b[0m");
    out
}
// Give the DEC pair identical text and attributes on both halves. The
// content always spans 80 logical columns, including the two-cell gaps.
fn lettering(w: usize, n: usize) -> Vec<u8> {
    let mut out = Vec::new();
    let scale = w / 80;
    let rows = 25 * scale;
    let top = 17 * scale;
    let page = (n / FRAMES) % PAGES;
    let first = top + (rows - top - 5 * scale).div_ceil(2);
    let step = n % FRAMES;
    let fade = (step.min(FRAMES - step) as f32 / 5.).min(1.);
    let head = step as f32 / FRAMES as f32 * 126. - 10.;
    let paper = [5., 13., 29.];
    for y in top..rows {
        write!(out, "\x1b[{};1H", y + 1).unwrap();
        color(&mut out, false, paper);
        if y == top {
            out.extend_from_slice(b"\x1b#6");
            for x in 0..w / 2 {
                let t = x as f32 / (w / 2) as f32;
                let beam = phosphor(head - t * 80. - 18.);
                color(&mut out, true, spectrum(t).map(|v| v * (0.48 + beam)));
                let ch = if x < 2 || x >= w / 2 - 2 {
                    " "
                } else if x == 2 || x == w / 2 - 3 {
                    "◆"
                } else {
                    "─"
                };
                out.extend_from_slice(ch.as_bytes());
            }
        } else if y == rows - 1 {
            let space = w / 2 - 17;
            out.extend(vec![b' '; space]);
            color(&mut out, true, [83., 142., 157.]);
            write!(
                out,
                "\x1b[4m{}\x1b[24m  \x1b[73m{}\x1b[75m/\x1b[74m{}\x1b[75m  \x1b[3m{}\x1b[23m",
                words::VIDEO,
                page + 1,
                PAGES,
                words::GLASS
            )
            .unwrap();
            out.extend(vec![b' '; w - space - 28]);
        } else if (first..first + 5 * scale).contains(&y) {
            let row = (y - first) / scale;
            if scale == 2 {
                out.extend_from_slice(if (y - first).is_multiple_of(2) {
                    b"\x1b#3"
                } else {
                    b"\x1b#4"
                });
            }
            let pair = &caption(page)[row * 2..][..2];
            let mut x = 38 - cells(pair[0]);
            out.extend(vec![b' '; x]);
            for (i, phrase) in pair.iter().enumerate() {
                if i != 0 {
                    color(&mut out, true, [105., 151., 185.]);
                    out.extend_from_slice(JEWEL.as_bytes());
                    x += 5;
                }
                let len = cells(phrase);
                let mid = (x + len / 2) as f32;
                let hue = spectrum(i as f32 * 0.52 + row as f32 * 0.112);
                let beam = phosphor((head - mid - 12. - row as f32 * 3.) * 0.55);
                let base = mix([70., 92., 119.], hue, 0.55);
                color(
                    &mut out,
                    true,
                    mix(paper, mix(base, [210., 255., 250.], beam * 0.65), fade),
                );
                out.extend_from_slice(phrase.as_bytes());
                x += len;
            }
            out.extend(vec![b' '; 80 - x]);
        } else {
            out.extend(vec![b' '; w]);
        }
    }
    out.extend_from_slice(b"\x1b[0m");
    out
}
fn frame(w: usize, n: usize, turn: bool) -> Vec<u8> {
    let mut bytes = paint(w, n, turn);
    bytes.extend(lettering(w, n));
    bytes
}

/// The physical grids used for the small and large editions.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Grid {
    /// 80 columns and 25 rows.
    Compact,
    /// 160 columns and 50 rows, with DEC double-height captions.
    Large,
}
impl Grid {
    /// Return the columns and rows needed to display a frame.
    pub const fn size(self) -> (usize, usize) {
        match self {
            Self::Compact => (80, 25),
            Self::Large => (160, 50),
        }
    }
    /// Draw one UTF-8 frame, starting at the top left. The caption changes
    /// every [FRAMES] ticks. Set `turn` to turn the glass as the beam passes.
    pub fn frame(self, tick: usize, turn: bool) -> Vec<u8> {
        frame(self.size().0, tick, turn)
    }
    /// Write one native UTF-8 frame with a SAUCE record and an encoding comment.
    pub fn ansi(self, tick: usize, turn: bool) -> Vec<u8> {
        sauce::hybrid(self, tick, turn)
    }
    /// Write an IBM VGA still with CP437 captions and iCE colors.
    pub fn cp437(self) -> Vec<u8> {
        sauce::classic(self)
    }
}
