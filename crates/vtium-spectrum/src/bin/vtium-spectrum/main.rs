//! A thin front end. The caller chooses whether a frame goes to a terminal or file.
#![forbid(unsafe_code)]
mod words;
use std::io::{self, IsTerminal, Write};
use std::process::ExitCode;
use std::time::{Duration, Instant};
use vtium_spectrum::{FRAMES, Grid, PAGES};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let mode = args.next().unwrap_or_else(|| "play".into());
    if mode == "--help" {
        println!("{}", words::USAGE);
        return Ok(());
    }
    let mut out = io::stdout().lock();
    let live = matches!(mode.as_str(), "play" | "loop");
    let grid = match args.next().as_deref() {
        None if live
            && rustix::termios::tcgetwinsize(&out)
                .is_ok_and(|s| s.ws_col >= 160 && s.ws_row >= 50) =>
        {
            Grid::Large
        }
        None | Some("80") => Grid::Compact,
        Some("160") => Grid::Large,
        _ => return Err(words::USAGE.into()),
    };
    let mut rest = args.peekable();
    let turn = rest.next_if(|a| a == "turn").is_some();
    let page = match rest.next() {
        Some(p) if !live && mode != "cp437" => p
            .parse::<usize>()
            .ok()
            .filter(|n| (1..=PAGES).contains(n))
            .ok_or(words::USAGE)?,
        None => 1,
        _ => return Err(words::USAGE.into()),
    };
    if rest.next().is_some() || turn && mode == "cp437" {
        return Err(words::USAGE.into());
    }
    if live {
        if !out.is_terminal()
            || std::env::var("TERM_PROGRAM").as_deref() != Ok("vtium")
            || std::env::var_os("NO_COLOR").is_some()
        {
            return Err(words::CONSOLE.into());
        }
        return play(&mut out, grid, turn, mode == "loop");
    }
    if out.is_terminal() {
        return Err(words::PIPE.into());
    }
    let tick = (page - 1) * FRAMES + 49;
    let data = match mode.as_str() {
        "sample" => grid.frame(tick, turn),
        "ans" => grid.ansi(tick, turn),
        "cp437" => grid.cp437(),
        _ => return Err(words::USAGE.into()),
    };
    out.write_all(&data)?;
    out.flush()?;
    Ok(())
}

// Only the standalone player reads the clock. Slow displays still get
// a full interval to read each caption and no burst of late frames.
#[expect(
    clippy::disallowed_methods,
    reason = "The standalone demo paces terminal writes."
)]
fn play(
    out: &mut io::StdoutLock<'_>,
    grid: Grid,
    turn: bool,
    repeat: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let (cols, rows) = grid.size();
    loop {
        for n in 0..FRAMES * PAGES {
            let deadline = Instant::now() + Duration::from_millis(80);
            let size = rustix::termios::tcgetwinsize(&*out)?;
            if usize::from(size.ws_col) < cols || usize::from(size.ws_row) < rows {
                return Err(words::small(cols, rows).into());
            }
            out.write_all(&grid.frame(n + 10, turn))?;
            out.flush()?;
            std::thread::sleep(deadline.saturating_duration_since(Instant::now()));
        }
        if !repeat {
            break;
        }
    }
    writeln!(out)?;
    Ok(())
}
