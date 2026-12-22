use super::*;

#[test]
fn captions_fit_without_splitting_a_phrase() {
    assert_eq!(cells("A界é"), 4);
    for pair in words::VOICES.as_chunks::<2>().0 {
        assert!(cells(pair[0]) <= 36 && cells(pair[1]) <= 35, "{pair:?}");
    }
    assert!(caption(0)[0].contains("Many voices"));
}

#[test]
fn turn_closes_and_keeps_live_unicode() {
    for w in [80, 160] {
        let a = frame(w, 0, true);
        assert_ne!(a, frame(w, FRAMES / 4, true));
        assert_eq!(a, frame(w, FRAMES * PAGES, true));
        let s = std::str::from_utf8(&a).unwrap();
        assert!(s.contains("◆") && s.contains("▀"));
        let term = terminal(w, w * 5 / 16, &a);
        assert_eq!(term.screen().cursor().1, w * 5 / 16 - 1);
    }
}

#[test]
fn afterglow_changes_the_color_but_keeps_the_words_in_place() {
    let a = frame(160, 10, false);
    let b = frame(160, FRAMES / 2, false);
    let footer = |f: Vec<u8>| {
        let s = String::from_utf8(f).unwrap();
        s.split_once("\x1b[35;1H").unwrap().1.to_owned()
    };
    let (a, b) = (footer(a), footer(b));
    assert!(a != b);
    let plain = |s: &str| s.chars().filter(|c| !c.is_ascii()).collect::<String>();
    assert_eq!(plain(&a), plain(&b));
}

#[test]
fn pages_show_every_voice_once_and_wrap() {
    for w in [80, 160] {
        let page = |p: usize| String::from_utf8(frame(w, FRAMES * p, false)).unwrap();
        let count = 4;
        assert!(page(0) != page(1));
        assert!(page(0) == page(count));
        let cycle = (0..count).map(page).collect::<String>();
        assert_eq!(words::VOICES.len(), 40);
        for phrase in words::VOICES {
            assert_eq!(cycle.matches(phrase).count(), w / 80, "{phrase}");
        }
    }
}

#[test]
fn diamonds_hold_the_center_and_rtl_runs_read_from_the_right() {
    use vtium_term::{Age, Glyph};
    for w in [80, 160] {
        let height = w * 5 / 16;
        for page in 0..PAGES {
            let bytes = lettering(w, page * FRAMES + 20);
            let term = terminal(w, height, &bytes);
            let view = term.screen().frame(term.palette(), Age::NEVER);
            let mut seen = 0;
            for row in 17 * w / 80 + 1..height - 1 {
                let marks: Vec<_> = view
                    .cells(row)
                    .enumerate()
                    .filter_map(|(col, c)| matches!(c.glyph, Glyph::Char('◆')).then_some(col))
                    .collect();
                if marks.is_empty() {
                    continue;
                }
                assert_eq!(marks, [40], "grid {w} page {page} row {row}");
                let pair = &words::VOICES[page * PER_PAGE + (seen / (w / 80)) * 2..][..2];
                for (side, text) in pair.iter().enumerate() {
                    let len = cells(text);
                    let x = if side == 0 { 38 - len } else { 43 };
                    let first = view.cell(row, x).unwrap();
                    let last = view.cell(row, x + len - 1).unwrap();
                    if text.starts_with(['أ', 'ק', 'ص']) {
                        assert!(first.rtl && last.rtl);
                        assert_eq!((first.col, last.col), (x + len - 1, x));
                    } else {
                        assert_eq!((first.col, last.col), (x, x + len - 1));
                    }
                }
                seen += 1;
            }
            assert_eq!(seen, w / 16);
        }
    }
}

#[test]
fn large_captions_are_pairs_and_the_page_counter_has_two_baselines() {
    use vtium_term::{Age, LineSize};
    let stream = lettering(160, 12);
    let term = terminal(160, 50, &stream);
    let view = term.screen().frame(term.palette(), Age::NEVER);
    assert_eq!(view.size(34), LineSize::DoubleWidth);
    for row in (37..47).step_by(2) {
        assert_eq!(view.size(row), LineSize::DoubleHeightTop);
        assert_eq!(view.size(row + 1), LineSize::DoubleHeightBottom);
    }
    let attrs: Vec<_> = view.cells(49).map(|c| c.attrs.script()).collect();
    assert!(
        attrs
            .windows(3)
            .any(|a| a[0] != a[1] && a[1] != a[2] && a[0] != a[2])
    );
}

#[test]
fn hybrid_preserves_a_complete_unicode_frame_and_declares_its_encoding() {
    for grid in [Grid::Compact, Grid::Large] {
        for page in 0..PAGES {
            let tick = page * FRAMES + 49;
            let bytes = grid.ansi(tick, false);
            let body = grid.frame(tick, false);
            assert!(bytes.starts_with(&body));
            let trailer = &bytes[body.len()..];
            assert_eq!(trailer.len(), 198);
            assert!(trailer.starts_with(b"\x1aCOMNTUTF-8"));
            check_record(grid, &trailer[70..], body.len(), 1);
            let (w, h) = grid.size();
            let term = terminal(w, h, &bytes[..body.len()]);
            assert_eq!(term.screen().cursor().1, h - 1);
        }
    }
}
fn check_record(grid: Grid, r: &[u8], len: usize, comments: u8) {
    let (w, h) = grid.size();
    assert_eq!(&r[..7], b"SAUCE00");
    assert_eq!(
        u32::from_le_bytes(r[90..94].try_into().unwrap()) as usize,
        len
    );
    assert_eq!(&r[94..100], &[1, 1, w as u8, 0, h as u8, 0]);
    assert_eq!(r[104], comments);
}
#[test]
fn classic_round_trips_through_the_viewer() {
    for grid in [Grid::Compact, Grid::Large] {
        let data = grid.cp437();
        let n = data.len() - 129;
        assert_eq!(data[n], 26);
        check_record(grid, &data[n + 1..], n, 0);
        let pic = vtium_ansi::Picture::parse(&data, 37, false).unwrap();
        assert_eq!((pic.width(), pic.height()), grid.size());
        assert!(!pic.truncated() && pic.malformed.is_none());
        assert_eq!(pic.dropped(), 0);
        assert_eq!(pic.sauce.unwrap().flags, 19);
    }
}
